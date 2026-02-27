mod matrix;
mod tests;
mod tic_tac_toe;

use crate::matrix::matrix::Matrix;
use crate::tic_tac_toe::tic_tac_toe::TicTacToeGame;

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, poll, read};
use ratatui::{
    DefaultTerminal, Frame,
    buffer::Buffer,
    layout::{Constraint, Flex, Layout, Rect},
    style::Stylize,
    symbols::border,
    text::{Line, Text},
    widgets::{Block, Paragraph, Widget},
};
use std::{
    env, io,
    time::{Duration, Instant},
};

#[derive(Debug, Default)]
pub struct App {
    counter: u8,
    tictactoe: TicTacToeGame,
    matrix: Matrix,
    exit: bool,
}

impl Widget for &App {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let title = Line::from(" Counter App Tutorial ".bold());
        let instructions = Line::from(vec![
            " Decrement ".into(),
            "<Left>".blue().bold(),
            " Increment ".into(),
            "<Right>".blue().bold(),
            " Quit ".into(),
            "<Q> ".blue().bold(),
        ]);
        let block = Block::bordered()
            .title(title.centered())
            .title_bottom(instructions.centered())
            .border_set(border::THICK);

        let counter_text = Text::from(vec![
            Line::from(vec!["Value: ".into(), self.counter.to_string().yellow()]),
            Line::from(""),
            Line::from(""),
            Line::from("TicTacToe: <T>"),
            Line::from("Matrix: <M>"),
        ]);

        Paragraph::new(counter_text)
            .centered()
            .block(block)
            .render(area, buf);
    }
}

impl App {
    pub fn run(mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        let mut delta: Duration = Duration::from_secs(0);
        let mut prev_instant;
        while !self.exit {
            prev_instant = Instant::now();
            if self.tictactoe.open {
                self.tictactoe.handle_events()?;
            } else if self.matrix.is_running {
                self.matrix
                    .update_state(terminal.get_frame().area(), delta)?;
            } else {
                self.handle_events()?;
            }
            terminal.draw(|frame| self.draw(frame))?;
            delta = Instant::now().duration_since(prev_instant);
        }
        Ok(())
    }

    fn draw(&self, frame: &mut Frame) {
        if self.tictactoe.open {
            let tictactoe_area = popup_area(frame.area(), 50, 50);
            frame.render_widget(&self.tictactoe, tictactoe_area);
        } else if self.matrix.is_running {
            let matrix_area = popup_area(
                Rect {
                    x: 0,
                    y: 0,
                    width: 10,
                    height: 10,
                },
                100,
                100,
            );
            frame.render_widget(&self.matrix, matrix_area);
        } else {
            frame.render_widget(self, frame.area());
        }
    }

    fn start_tictactoe(&mut self) {
        self.tictactoe = TicTacToeGame::new();
    }

    fn start_matrix(&mut self) {
        let matrix = Matrix::default();
        self.matrix = matrix;
    }

    fn increment_counter(&mut self) {
        self.counter += 1;
    }
    fn decrement_counter(&mut self) {
        self.counter -= 1;
    }

    fn exit(&mut self) {
        self.exit = true;
    }

    fn handle_key_event(&mut self, key_event: KeyEvent) {
        match key_event.code {
            KeyCode::Char('q') => self.exit(),
            KeyCode::Left => self.decrement_counter(),
            KeyCode::Right => self.increment_counter(),
            KeyCode::Char('t') => self.start_tictactoe(),
            KeyCode::Char('m') => self.start_matrix(),
            _ => {}
        }
    }

    fn handle_events(&mut self) -> io::Result<()> {
        let timeout = Duration::from_secs_f64(1.0 / 50.0);
        if poll(timeout)? {
            match read()? {
                Event::Key(key_event) if key_event.kind == KeyEventKind::Press => {
                    self.handle_key_event(key_event)
                }
                _ => {}
            };
        }

        Ok(())
    }
}

fn main() -> color_eyre::Result<()> {
    let args: Vec<String> = env::args().collect();
    color_eyre::install()?;

    if args.len() == 1 {
        let app = App::default();
        ratatui::run(|terminal| app.run(terminal))?;
    }

    match args[1].as_str() {
        "m" => {
            let matrix = Matrix::default();
            ratatui::run(|terminal| matrix.run(terminal))?;
        }
        _ => {}
    }

    Ok(())
}

fn popup_area(area: Rect, percent_x: u16, percent_y: u16) -> Rect {
    let vertical = Layout::vertical([Constraint::Percentage(percent_y)]).flex(Flex::Center);
    let horizontal = Layout::horizontal([Constraint::Percentage(percent_x)]).flex(Flex::Center);
    let [area] = vertical.areas(area);
    let [area] = horizontal.areas(area);
    area
}
