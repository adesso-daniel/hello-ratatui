// TODO: brightness of new letters does not work
// Code terminal doesn't support colors

pub mod matrix {
    use crossterm::event::{poll, read};
    use rand::RngExt;
    use ratatui::style::{Color, Style};
    use std::time::{Duration, Instant};

    use crate::*;

    const POSSIBLE_LETTERS: &str = "ｱｲｳｴｵｶｷｸｹｺｻｼｽｾｿﾀﾁﾂﾃﾄﾅﾆﾇﾈﾉﾊﾋﾌﾍﾎﾏﾐﾒﾓﾔﾕﾖﾗﾘﾙﾚﾛﾜﾝｦ";
    const POSSIBLE_LETTERS_ASCII: &str = "0987654321-QWERTYUIOPASDFGHJKZXCVBNM";
    const MAX_BRIGHTNESS: usize = 10;

    #[derive(Debug, Default)]
    struct Coord {
        x: u16,
        y: f32,
    }

    impl PartialEq for Coord {
        fn eq(&self, other: &Self) -> bool {
            self.x == other.x && self.y == other.y
        }
    }

    #[derive(Debug, Default)]
    struct Letter {
        position: Coord,
        character: String,
        brightness: usize,
        velocity: f32,
    }

    impl Letter {
        fn new(pos_x: u16, pos_y: u16, velocity: f32) -> Letter {
            Letter {
                position: Coord {
                    x: pos_x,
                    y: pos_y as f32,
                },
                character: get_char_random(),
                brightness: MAX_BRIGHTNESS - 1,
                velocity,
            }
        }
    }

    #[derive(Debug, Default)]
    pub struct Matrix {
        pub is_running: bool,
        letters: Vec<Letter>,
        colors: [u8; MAX_BRIGHTNESS],
        columns: Vec<Vec<Letter>>,
    }

    impl Widget for &Matrix {
        fn render(self, area: Rect, buf: &mut Buffer) {
            for letter in self.letters.iter() {
                let color_index = letter.brightness;
                let color = Color::Indexed(self.colors[color_index]);
                let chr = Paragraph::new(letter.character.to_string())
                    .style(Style::new().fg(color).bg(Color::Black).bold());
                let position = Rect::new(letter.position.x, letter.position.y as u16, 1, 1);
                chr.render(position, buf);
            }

            let chr = Paragraph::new(self.letters.len().to_string());
            chr.render(Rect::new(0, 0, area.width, 1), buf);
        }
    }

    impl Matrix {
        pub fn default() -> Matrix {
            Matrix {
                is_running: true,
                letters: vec![],
                columns: vec![],
                colors: [0, 16, 22, 28, 34, 40, 46, 82, 118, 255],
            }
        }

        fn init_letters(area: Rect) -> Vec<Letter> {
            let mut result = vec![];
            for y in 0..area.height {
                for x in 0..area.width {
                    result.push(Letter::new(x, y, 0.0));
                }
            }
            result
        }

        pub fn run(mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
            let area = terminal.get_frame().area();

            // self.letters = Matrix::init_letters(area);

            let mut delta: Duration = Duration::from_secs(0);
            let mut prev_instant;
            while self.is_running {
                prev_instant = Instant::now();
                self.update_state(terminal.get_frame().area(), delta)?;

                terminal.draw(|frame| self.draw(frame))?;

                delta = Instant::now().duration_since(prev_instant);
            }
            Ok(())
        }

        fn draw(&self, frame: &mut Frame<'_>) {
            frame.render_widget(self, frame.area());
        }

        fn exit(&mut self) {
            self.is_running = false;
        }

        fn handle_key_event(&mut self, key_event: KeyEvent) {
            match key_event.code {
                KeyCode::Char('q') => self.exit(),
                _ => {}
            }
        }

        fn change_letters(&mut self, area: Rect) -> io::Result<()> {
            let mut rng = rand::rng();
            for _ in 0..20 {
                let random_index: usize = rng.random_range(..(area.width * area.height) as usize);
                self.letters[random_index].character = get_char_random();
            }
            Ok(())
        }

        fn update_position(&mut self, area: Rect, delta: Duration) {
            let mut letters_to_delete = vec![];
            let mut index: usize = 0;
            let mut rng = rand::rng();
            let mut new_letters: Vec<Letter> = vec![];

            for letter in self.letters.iter_mut() {
                if letter.position.y as u16 > area.height
                    || letter.position.x > area.width
                    || letter.brightness == 0
                {
                    letters_to_delete.insert(0, index);
                    continue;
                }
                let prev_position = letter.position.y as u16;
                let new_position =
                    letter.position.y + letter.velocity * delta.as_millis() as f32 / 1000.0;

                // If the letter has moved, spawn a new letter behind it
                if letter.position.y as u16 > prev_position {
                    let new_brightness: usize =
                        if letter.brightness == MAX_BRIGHTNESS - 1 || rng.random_ratio(1, 3) {
                            letter.brightness - 1
                        } else {
                            letter.brightness
                        };
                    if new_brightness == 0 {
                        continue;
                    }
                    let new_letter = Letter {
                        position: Coord {
                            x: letter.position.x,
                            y: letter.position.y,
                        },
                        character: letter.character.clone(),
                        brightness: new_brightness,
                        velocity: letter.velocity,
                    };
                    new_letters.push(new_letter);
                }

                letter.position.y = new_position;

                index += 1;
            }

            self.letters.append(&mut new_letters);

            // remove off-screen or expired letters
            for idx in letters_to_delete {
                self.letters.remove(idx);
            }
        }

        fn update_brightness(&mut self, area: Rect) {
            let mut rng = rand::rng();
            let mut letters_brightness: Vec<usize> = vec![];

            for letter in self.letters.iter() {
                letters_brightness.push(letter.brightness);
            }

            for letter in self.letters.iter_mut().rev() {
                // reduce this brightness by one step

                // copy brightness from the letter above
                let current_coords = Coord {
                    x: letter.position.x,
                    y: letter.position.y,
                };
                let current_index = coord_to_index(&current_coords, area);
                // if current_index > letters_brightness.len() - 1 {
                //     return Ok(());
                // }
                letter.brightness = letters_brightness[current_index];

                // if we're at the top, skip
                if current_coords.y == 0.0 {
                    continue;
                }

                let prev_letter_coords = Coord {
                    x: current_coords.x,
                    y: (current_coords.y - 1.0),
                };

                let prev_letter_index = coord_to_index(&prev_letter_coords, area);

                letter.brightness = letters_brightness[prev_letter_index];

                // 1 in 3 chance to reduce brightness, if it isn't maximum
                if letters_brightness[prev_letter_index] > 0
                    && (rng.random_ratio(1, 3)
                        || letters_brightness[prev_letter_index] == MAX_BRIGHTNESS)
                {
                    letters_brightness[prev_letter_index] -= 1;
                }
            }
        }

        pub fn spawn_new_letter(&mut self, area: Rect) -> io::Result<()> {
            let mut rng = rand::rng();
            let random_index: usize = rng.random_range(..area.width as usize);
            let velocity = rng.random_range(2..10);
            self.letters.push(Letter {
                position: Coord {
                    x: random_index as u16,
                    y: 0.0,
                },
                character: get_char_random(),
                brightness: MAX_BRIGHTNESS - 1,
                velocity: velocity as f32,
            });

            Ok(())
        }

        /// Do logic
        pub fn update_state(&mut self, area: Rect, delta: Duration) -> io::Result<()> {
            if poll(Duration::from_secs_f64(1.0 / 60.0))? {
                // It's guaranteed that `read` won't block, because `poll` returned
                // `Ok(true)`.
                match read()? {
                    Event::Key(key_event) if key_event.kind == KeyEventKind::Press => {
                        self.handle_key_event(key_event)
                    }
                    // Event::Resize(x, y) => {
                    //     println!("Window resized to {}x{}", x, y);
                    //     self.letters = Matrix::init_letters(Rect {
                    //         x: 0,
                    //         y: 0,
                    //         width: x,
                    //         height: y,
                    //     })
                    // }
                    _ => {}
                };
            }
            // self.change_letters(area)?;
            // self.update_brightness(area);
            self.spawn_new_letter(area)?;
            self.update_position(area, delta);

            Ok(())
        }
    }

    fn get_char_random() -> String {
        let mut rng = rand::rng();
        let num_chars = POSSIBLE_LETTERS.chars().count() + POSSIBLE_LETTERS_ASCII.chars().count();
        let pos: usize = rng.random_range(..num_chars - 1);
        let random_char = get_char_at(pos);
        return random_char;
    }

    fn get_char_at(pos: usize) -> String {
        let three_bytes_index = POSSIBLE_LETTERS_ASCII.len();
        let character = if pos < three_bytes_index {
            (POSSIBLE_LETTERS_ASCII[pos..(pos + 1)]).to_string()
        } else {
            let adjusted_position = (pos - three_bytes_index) * 3;
            (POSSIBLE_LETTERS[adjusted_position..(adjusted_position + 3)]).to_string()
        };
        return character;
    }

    fn coord_to_index(coord: &Coord, area: Rect) -> usize {
        (coord.y as u16 * area.width + coord.x) as usize
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn maths() {
            let inline_data = [
                (0, "0"),
                (9, "1"),
                (35, "M"),
                (36, "ｱ"),
                (37, "ｲ"),
                (38, "ｳ"),
                (39, "ｴ"),
            ];

            for test in inline_data {
                let pos = test.0;
                let character = get_char_at(pos);

                assert_eq!(test.1, character);
            }
        }

        #[test]
        fn japanese_works() {
            let character = get_char_at(36);
            let expected = "ｱ";
            assert_eq!(expected, character)
        }
        #[test]
        fn ascii_works() {
            let character = get_char_at(35);
            let expected = "M";
            assert_eq!(expected, character)
        }

        #[test]
        fn coord_to_index_works() {
            let result = coord_to_index(
                &Coord { x: 0, y: 1.0 },
                Rect {
                    x: 0,
                    y: 0,
                    width: 10,
                    height: 10,
                },
            );
            assert_eq!(10, result);
        }

        #[test]
        fn coords_are_set_correct() {
            // 0,0 is the top left and 10,10 is the bottom right (in a 10 by 10 area)
            let area = Rect {
                x: 0,
                y: 0,
                width: 10,
                height: 10,
            };
            let mut matrix = Matrix::default();
            matrix.letters = Matrix::init_letters(area);
            assert_eq!(Coord { x: 0, y: 0.0 }, matrix.letters[0].position);
            assert_eq!(Coord { x: 9, y: 9.0 }, matrix.letters[99].position);

            for i in 0..10u16 {
                assert_eq!(Coord { x: i, y: 0.0 }, matrix.letters[i as usize].position);
            }
            for i in 0..10 {
                assert_eq!(
                    Coord { x: 0, y: i as f32 },
                    matrix.letters[(i * 10) as usize].position
                );
            }
        }

        // #[test]
        // fn colors_work() {
        //     let mut matrix = Matrix::default();
        //     let area = Rect {
        //         width: 16,
        //         height: 1,
        //         x: 0,
        //         y: 0,
        //     };

        //     let mut buf = Buffer::empty(Rect::new(0, 0, 16, 1));

        //     let counter_text = Line::from(vec![
        //         "0".black(),
        //         "1".red(),
        //         "2".green(),
        //         "3".yellow(),
        //         "4".blue(),
        //         "5".magenta(),
        //         "6".cyan(),
        //         "7".gray(),
        //         "8".dark_gray(),
        //         "9".light_red(),
        //         "A".light_green(),
        //         "B".light_yellow(),
        //         "C".light_blue(),
        //         "D".light_magenta(),
        //         "E".light_cyan(),
        //         "F".white(),
        //     ]);

        //     let mut expected = Buffer::with_lines(vec!["0123456789ABCDEF"]);
        //     for i in 0..16u8 {
        //         expected.set_style(
        //             Rect::new(i as u16, 0, 1, 1),
        //             Style::new().fg(Color::Indexed(i)),
        //         );
        //     }

        //     Paragraph::new(counter_text).render(area, &mut buf);

        //     assert_eq!(expected, buf)
        // }

        #[test]
        fn floor_f32() {
            assert_eq!(1u16, 1.1f32 as u16);
            assert_eq!(1u16, 1.9f32 as u16);
        }
    }
}
