pub mod tic_tac_toe {
    use rand::prelude::*;
    use ratatui::{
        style::{Modifier, Style},
        widgets::Padding,
    };

    use crate::*;

    const WIN_PATTERNS: [u16; 8] = [
        0b_111_000_000,
        0b_000_111_000,
        0b_000_000_111,
        0b_100_100_100,
        0b_010_010_010,
        0b_001_001_001,
        0b_100_010_001,
        0b_001_010_100,
    ];

    #[derive(Debug, Default)]
    pub struct TicTacToeBoard {
        player_markers: u16,
        cpu_markers: u16,
    }

    #[derive(Debug, Default)]
    pub struct TicTacToeGame {
        game_state: GameState,
        pub open: bool,
        board: TicTacToeBoard,
        cursor_pos_x: u8,
        cursor_pos_y: u8,
        player_score: u8,
        cpu_score: u8,
    }

    #[derive(Debug, Default)]
    struct GameState {
        game_over: bool,
        draw: bool,
        player_win: bool,
    }

    impl Copy for TicTacToeBoard {}
    impl Clone for TicTacToeBoard {
        fn clone(&self) -> TicTacToeBoard {
            *self
        }
    }

    impl Widget for &TicTacToeBoard {
        fn render(self, area: Rect, buf: &mut Buffer) {
            let board = Text::from(self.stringify());
            board.render(area, buf);
        }
    }

    impl TicTacToeBoard {
        fn default() -> TicTacToeBoard {
            TicTacToeBoard {
                player_markers: 0,
                cpu_markers: 0,
            }
        }

        fn is_cell_available(&self, index: u8) -> bool {
            let position = self.cell_index_to_bit(index);
            let bit_match = (self.player_markers | self.cpu_markers) & position;
            position != bit_match
        }

        fn set_cell(&mut self, index: u8, is_player: bool) {
            let position = self.cell_index_to_bit(index);
            if is_player {
                self.player_markers = self.player_markers | position;
            } else {
                self.cpu_markers = self.cpu_markers | position;
            }
        }

        /// Turn an index into a binary number.
        ///
        /// 'reverse' the indexing so that 0 is the leftmost digit
        ///
        /// ex index: 1 -> 0b010000000
        fn cell_index_to_bit(&self, index: u8) -> u16 {
            (1 << (8 - index)) as u16
        }

        fn get_marker_symbol(&self, cell_index: u8) -> String {
            let position = self.cell_index_to_bit(cell_index);

            match position {
                pos if pos == (pos & self.player_markers) => "O".to_string(),
                pos if pos == (pos & self.cpu_markers) => "X".to_string(),
                _ => " ".to_string(),
            }
        }

        fn stringify(&self) -> Vec<Line<'_>> {
            let mut result: Vec<Line> = Vec::new();

            for idx in [0, 3, 6] {
                let line: Line = Line::from(vec![
                    "[".into(),
                    self.get_marker_symbol(idx + 0).into(),
                    "][".into(),
                    self.get_marker_symbol(idx + 1).into(),
                    "][".into(),
                    self.get_marker_symbol(idx + 2).into(),
                    "]".into(),
                ]);

                result.insert(idx as usize / 3, line);
            }
            result
        }
    }

    impl Widget for &TicTacToeGame {
        fn render(self, area: Rect, buf: &mut Buffer) {
            let title = Line::from(" TIC TAC TOE ".bold());
            let instructions = Line::from(vec![
                " Place Marker: ".into(),
                "<Space>".into(),
                " New Game: ".into(),
                "<N>".into(),
                " Exit: ".into(),
                "<Q>".into(),
            ]);
            let block = Block::bordered()
                .title(title.centered())
                .light_green()
                .padding(Padding::top(1))
                .title_bottom(instructions.centered())
                .border_set(border::ROUNDED);

            let mut score = vec![Line::from(vec![
                "Score: ".into(),
                self.player_score.to_string().yellow(),
                " | ".into(),
                self.cpu_score.to_string().yellow(),
            ])];

            let mut content = self.board.stringify();
            let mut empty_line = vec![Line::default()];
            content.append(&mut empty_line);
            content.append(&mut score);

            let paragraph = Paragraph::new(content).centered().block(block);
            paragraph.render(area, buf);

            let game_state = self.check_is_game_over();

            if !game_state.game_over {
                // Only render the cursor while playing
                let cursor = self.get_cursor_rect(area);
                let cursor_style = Style::default().add_modifier(Modifier::REVERSED);
                buf.set_style(cursor, cursor_style);
                return;
            }

            let mut lines = vec![
                Line::default(),
                Line::default(),
                Line::raw("[ ][ ][ ]"),
                Line::raw("[W][I][N]"),
            ];
            if game_state.draw {
                lines.insert(2, Line::raw("[D][ ][R]"));
                lines.pop();
                lines.insert(4, Line::raw("[A][ ][W]"));
            } else if game_state.player_win {
                lines.insert(2, Line::raw("[Y][O][U]"));
            } else {
                lines.insert(2, Line::raw("[C][P][U]"));
            }
            let paragraph = Paragraph::new(lines).centered();
            paragraph.render(area, buf);
        }
    }

    impl TicTacToeGame {
        pub fn new() -> TicTacToeGame {
            TicTacToeGame {
                game_state: GameState::default(),
                open: true,
                board: TicTacToeBoard::default(),
                cursor_pos_x: 1,
                cursor_pos_y: 1,
                player_score: 0,
                cpu_score: 0,
            }
        }

        pub fn is_running(self) -> bool {
            self.open
        }

        pub fn board(&self) -> TicTacToeBoard {
            self.board
        }

        fn reset(&mut self) {
            self.board = TicTacToeBoard::default();
            self.game_state.game_over = false;
            self.game_state.draw = false;
            self.cursor_pos_x = 1;
            self.cursor_pos_y = 1;
        }

        fn new_game(&mut self) {
            let was_draw = self.game_state.draw;
            if self.game_state.game_over && !was_draw {
                if self.game_state.player_win {
                    self.player_score += 1;
                } else {
                    self.cpu_score += 1;
                }
            }
            self.reset();

            if self.game_state.player_win || was_draw {
                self.place_cpu_marker(true);
            }
        }

        fn exit(&mut self) {
            self.open = false;
        }

        fn cursor_left(&mut self) {
            if self.cursor_pos_x > 0 {
                self.cursor_pos_x -= 1;
            }
        }

        fn cursor_right(&mut self) {
            if self.cursor_pos_x < 2 {
                self.cursor_pos_x += 1;
            }
        }

        fn cursor_up(&mut self) {
            if self.cursor_pos_y > 0 {
                self.cursor_pos_y -= 1;
            }
        }

        fn cursor_down(&mut self) {
            if self.cursor_pos_y < 2 {
                self.cursor_pos_y += 1;
            }
        }

        fn place_player_marker(&mut self) -> bool {
            // Is the board full?
            if self.board.player_markers | self.board.cpu_markers == 0b_111_111_111 {
                return false;
            }

            let index = self.cursor_pos_y * 3 + self.cursor_pos_x;
            if !self.board.is_cell_available(index) {
                return false;
            }

            self.board.set_cell(index, true);

            return true;
        }

        fn place_marker(&mut self) {
            let game_state = self.check_is_game_over();
            if game_state.game_over {
                self.new_game();
                return;
            }

            if !self.place_player_marker() {
                return;
            }

            let game_state = self.check_is_game_over();

            if game_state.game_over {
                return;
            }

            self.place_cpu_marker(false);
        }

        fn place_cpu_marker(&mut self, first: bool) {
            if first {
                self.board.set_cell(4, false);
                return;
            }

            if self.board.player_markers | self.board.cpu_markers == 0b_111_111_111 {
                return;
            }

            let mut rng = rand::rng();

            loop {
                let index: u8 = rng.random_range(0..9);
                if self.board.is_cell_available(index) {
                    self.board.set_cell(index, false);
                    break;
                }
            }
        }

        fn check_is_draw(board: &TicTacToeBoard) -> bool {
            (board.cpu_markers | board.player_markers) == 0b_111_111_111
        }

        fn check_is_game_over(&self) -> GameState {
            // check both player and cpu markers against all win patterns to see if there's a winner
            for markers in [self.board.player_markers, self.board.cpu_markers] {
                for win in WIN_PATTERNS {
                    let is_winner = win == (win & markers);
                    if !is_winner {
                        continue;
                    }

                    if markers == (markers & self.board.player_markers) {
                        return GameState {
                            game_over: true,
                            draw: false,
                            player_win: true,
                        };
                    } else {
                        return GameState {
                            game_over: true,
                            draw: false,
                            player_win: false,
                        };
                    }
                }
            }

            if TicTacToeGame::check_is_draw(&self.board) {
                return GameState {
                    game_over: true,
                    draw: true,
                    player_win: false,
                };
            }
            return GameState::default();
        }

        fn get_cursor_rect(&self, area: Rect) -> Rect {
            let center = area.width / 2; // center of the whole terminal            
            // cursor x=0 is 4 characters left of the cener
            let cursor = Rect::new(
                area.x + center - 4 + (self.cursor_pos_x * 3) as u16,
                area.y + 2 + self.cursor_pos_y as u16,
                3,
                1,
            );
            cursor
        }

        fn handle_key_event(&mut self, key_event: KeyEvent) {
            match key_event.code {
                KeyCode::Left if !self.game_state.game_over => self.cursor_left(),
                KeyCode::Right if !self.game_state.game_over => self.cursor_right(),
                KeyCode::Up if !self.game_state.game_over => self.cursor_up(),
                KeyCode::Down if !self.game_state.game_over => self.cursor_down(),
                KeyCode::Char(' ') => self.place_marker(),
                KeyCode::Char('q') => self.exit(),
                KeyCode::Char('n') => self.new_game(),
                _ => {}
            }
        }

        pub fn handle_events(&mut self) -> io::Result<()> {
            match event::read()? {
                Event::Key(key_event) if key_event.kind == KeyEventKind::Press => {
                    self.handle_key_event(key_event)
                }
                _ => {}
            };
            Ok(())
        }
    }

    #[cfg(test)]
    mod tests {
        use ratatui::style::Style;

        use super::*;

        #[test]
        fn board_defaults_to_empty() {
            let board = TicTacToeBoard::default();

            assert_eq!(0, board.player_markers);
            assert_eq!(0, board.cpu_markers);
        }

        #[test]
        fn default_cursor_position_is_center() {
            let game = TicTacToeGame::new();
            assert_eq!(1, game.cursor_pos_x);
            assert_eq!(1, game.cursor_pos_y);
        }

        #[test]
        fn is_cell_available() {
            let game = TicTacToeGame::new();
            for i in 0..9u8 {
                let is_available = game.board.is_cell_available(i);
                assert_eq!(true, is_available);
            }
        }

        #[test]
        fn place_marker_updates_board() {
            let mut game = TicTacToeGame::new();
            let index = game.cursor_pos_y * 3 + game.cursor_pos_x;
            assert_eq!(index, 4);

            game.handle_key_event(KeyCode::Char(' ').into());
            let marker = game.board.get_marker_symbol(index);
            assert_eq!("O", marker);
        }

        #[test]
        fn set_cell_places_marker_correctly() {
            let mut game = TicTacToeGame::new();
            game.board.set_cell(2, true);
            assert_eq!(game.board.player_markers, 0b_001_000_000);
            game.board.set_cell(8, false);
            assert_eq!(game.board.cpu_markers, 0b_000_000_001);
        }

        #[test]
        fn key_left_moves_cursor() {
            let mut game = TicTacToeGame::new();
            game.handle_key_event(KeyCode::Left.into());
            assert_eq!(0, game.cursor_pos_x);
            game.handle_key_event(KeyCode::Left.into());
            assert_eq!(0, game.cursor_pos_x);
        }

        #[test]
        fn key_right_moves_cursor() {
            let mut game = TicTacToeGame::new();
            game.handle_key_event(KeyCode::Right.into());
            assert_eq!(2, game.cursor_pos_x);
            game.handle_key_event(KeyCode::Right.into());
            assert_eq!(2, game.cursor_pos_x);
        }

        #[test]
        fn key_up_moves_cursor() {
            let mut game = TicTacToeGame::new();
            game.handle_key_event(KeyCode::Up.into());
            assert_eq!(0, game.cursor_pos_y);
            game.handle_key_event(KeyCode::Up.into());
            assert_eq!(0, game.cursor_pos_y);
        }

        #[test]
        fn key_down_moves_cursor() {
            let mut game = TicTacToeGame::new();
            game.handle_key_event(KeyCode::Down.into());
            assert_eq!(2, game.cursor_pos_y);
            game.handle_key_event(KeyCode::Down.into());
            assert_eq!(2, game.cursor_pos_y);
        }

        /// Tests that the game board renders as a 3x3 grid of [ ]
        #[test]
        fn board_render() {
            let game = TicTacToeGame::new();
            let mut buf = Buffer::empty(Rect::new(0, 0, 9, 3));

            let expected = Buffer::with_lines(vec!["[ ][ ][ ]", "[ ][ ][ ]", "[ ][ ][ ]"]);
            game.board.render(buf.area, &mut buf);

            assert_eq!(buf, expected);
        }

        /// Tests that the widget renders with a centered title and instructions.
        ///
        /// Plus that the game board is rendered centered as well.
        #[test]
        fn game_render() {
            let game = TicTacToeGame::new();
            let mut buf = Buffer::empty(Rect::new(0, 0, 59, 7));
            let cursor_rect = game.get_cursor_rect(buf.area);
            let title_style = Style::new().bold();
            let overall_style = Style::new().light_green();
            let cursor_style = Style::default().add_modifier(Modifier::REVERSED);
            let mut expected = Buffer::with_lines(vec![
                "╭────────────────────── TIC TAC TOE ──────────────────────╮",
                "│                                                         │",
                "│                        [ ][ ][ ]                        │",
                "│                        [ ][ ][ ]                        │",
                "│                        [ ][ ][ ]                        │",
                "│                                                         │",
                "╰───── Place Marker: <Space> New Game: <N> Exit: <Q>──────╯",
            ]);
            game.render(buf.area, &mut buf);
            expected.set_style(Rect::new(23, 0, 13, 1), title_style);
            expected.set_style(Rect::new(0, 0, 59, 7), overall_style);
            expected.set_style(cursor_rect, cursor_style);
            assert_eq!(expected, buf);
        }

        #[test]
        fn game_render_player_win() {
            let mut game = TicTacToeGame::new();

            game.board.player_markers = 0b_111_010_010;
            game.board.cpu_markers = 0b_000_101_101;

            let mut buf = Buffer::empty(Rect::new(0, 0, 59, 7));
            let title_style = Style::new().bold();
            let overall_style = Style::new().light_green();
            let mut expected = Buffer::with_lines(vec![
                "╭────────────────────── TIC TAC TOE ──────────────────────╮",
                "│                                                         │",
                "│                        [Y][O][U]                        │",
                "│                        [ ][ ][ ]                        │",
                "│                        [W][I][N]                        │",
                "│                                                         │",
                "╰───── Place Marker: <Space> New Game: <N> Exit: <Q>──────╯",
            ]);
            game.render(buf.area, &mut buf);
            expected.set_style(Rect::new(23, 0, 13, 1), title_style);
            expected.set_style(Rect::new(0, 0, 59, 7), overall_style);
            assert_eq!(expected, buf);
        }

        #[test]
        fn game_reset_after_draw() {
            let mut game = TicTacToeGame::new();
            game.board.player_markers = 0b_101_101_010;
            game.board.cpu_markers = 0b_010_010_101;

            let mut buf = Buffer::empty(Rect::new(0, 0, 59, 7));
            let title_style = Style::new().bold();
            let overall_style = Style::new().light_green();
            let mut expected = Buffer::with_lines(vec![
                "╭────────────────────── TIC TAC TOE ──────────────────────╮",
                "│                                                         │",
                "│                        [D][ ][R]                        │",
                "│                        [ ][ ][ ]                        │",
                "│                        [A][ ][W]                        │",
                "│                                                         │",
                "╰───── Place Marker: <Space> New Game: <N> Exit: <Q>──────╯",
            ]);
            game.render(buf.area, &mut buf);
            expected.set_style(Rect::new(23, 0, 13, 1), title_style);
            expected.set_style(Rect::new(0, 0, 59, 7), overall_style);
            assert_eq!(expected, buf);

            game.handle_key_event(KeyCode::Char(' ').into());

            expected = Buffer::with_lines(vec![
                "╭────────────────────── TIC TAC TOE ──────────────────────╮",
                "│                                                         │",
                "│                        [ ][ ][ ]                        │",
                "│                        [ ][ ][ ]                        │",
                "│                        [ ][ ][ ]                        │",
                "│                                                         │",
                "╰───── Place Marker: <Space> New Game: <N> Exit: <Q>──────╯",
            ]);
            let cursor_rect = game.get_cursor_rect(buf.area);
            let cursor_style = Style::default().add_modifier(Modifier::REVERSED);
            expected.set_style(cursor_rect, cursor_style);
            expected.set_style(Rect::new(23, 0, 13, 1), title_style);
            expected.set_style(Rect::new(0, 0, 59, 7), overall_style);
            game.render(buf.area, &mut buf);
            assert_eq!(expected, buf);
        }

        #[test]
        fn player_win() {
            let mut game = TicTacToeGame::new();

            game.board.player_markers = 0b_111_010_010;
            game.board.cpu_markers = 0b_000_101_101;

            let game_state = game.check_is_game_over();
            assert_eq!(true, game_state.player_win);
        }

        #[test]
        fn cpu_win() {
            let mut game = TicTacToeGame::new();

            game.board.cpu_markers = 0b_111_010_010;
            game.board.player_markers = 0b_000_101_101;

            let game_state = game.check_is_game_over();
            assert_eq!(true, game_state.game_over);
            assert_eq!(false, game_state.player_win);
        }

        #[test]
        fn draw() {
            let mut game = TicTacToeGame::new();

            game.board.player_markers = 0b_101_101_010;
            game.board.cpu_markers = 0b_010_010_101;

            let game_state = game.check_is_game_over();
            assert_eq!(true, game_state.game_over);
            assert_eq!(true, game_state.draw);
            assert_eq!(false, game_state.player_win);
        }

        #[test]
        fn no_win() {
            let game = TicTacToeGame::new();
            let game_state = game.check_is_game_over();
            assert_eq!(false, game_state.game_over);
        }

        #[test]
        fn player_win_with_place_marker() {
            let mut game = TicTacToeGame::new();

            game.board.cpu_markers = 0b_101_000_000;
            game.board.player_markers = 0b_010_010_000;
            game.cursor_pos_x = 1;
            game.cursor_pos_y = 2;
            game.place_marker();

            let game_state = game.check_is_game_over();
            assert_eq!(true, game_state.game_over);
            assert_eq!(true, game_state.player_win);
        }

        #[test]
        fn returns_player_marker() {
            let mut game = TicTacToeGame::new();
            game.board.set_cell(0, true);
            let marker = game.board.get_marker_symbol(0);
            assert_eq!("O", marker)
        }

        #[test]
        fn returns_cpu_marker() {
            let mut game = TicTacToeGame::new();
            game.board.set_cell(0, false);
            let marker = game.board.get_marker_symbol(0);
            assert_eq!("X", marker)
        }

        #[test]
        fn returns_empty_marker() {
            let game = TicTacToeGame::new();
            let marker = game.board.get_marker_symbol(0);
            assert_eq!(" ", marker)
        }

        #[test]
        fn cpu_places_marker_automatically() {
            let mut game = TicTacToeGame::new();

            game.board.cpu_markers = 0b_000_000_000;
            game.board.player_markers = 0b_000_000_000;
            game.cursor_pos_x = 1;
            game.cursor_pos_y = 1;
            game.place_marker();

            assert_ne!(0b_000_000_000, game.board.cpu_markers)
        }
    }
}
