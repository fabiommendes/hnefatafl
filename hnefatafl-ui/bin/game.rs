use board_game::ai::tafl::Level;
use board_game::board::{Board, Outcome, Player};
use board_game::games::hnefatafl::{BoardWithPieces, Piece};
use hnefatafl_ui::{
    cell_at, draw_button, draw_centered, draw_focus, draw_focus_rect, draw_piece, draw_session,
    Opponent, Rect, Session, Setup, HEIGHT, WIDTH,
};
use pyxel::{Pyxel, PyxelCallback, COLOR_BLACK, COLOR_GRAY, COLOR_WHITE, COLOR_YELLOW};

const CENTER: i32 = WIDTH as i32 / 2;

const SIDES: [(Player, &str, Rect); 2] = [
    (Player::A, "Attackers", Rect::new(8, 62, 80, 24)),
    (Player::B, "Defenders", Rect::new(92, 62, 80, 24)),
];
const OPPONENTS: [(Opponent, &str, Rect); 5] = [
    (
        Opponent::Bot(Level::Easy),
        "Easy",
        Rect::new(8, 110, 80, 20),
    ),
    (
        Opponent::Bot(Level::Medium),
        "Medium",
        Rect::new(92, 110, 80, 20),
    ),
    (
        Opponent::Bot(Level::Hard),
        "Hard",
        Rect::new(8, 134, 80, 20),
    ),
    (
        Opponent::Bot(Level::Expert),
        "Expert",
        Rect::new(92, 134, 80, 20),
    ),
    (Opponent::Human, "Two players", Rect::new(8, 158, 164, 20)),
];
const START: Rect = Rect::new(8, 196, 164, 28);

const UNDO: Rect = Rect::new(8, 208, 80, 24);
const MENU: Rect = Rect::new(92, 208, 80, 24);

/// Rows of the menu, used to walk between the options with the arrow keys.
const MENU_ROWS: [&[Rect]; 5] = [
    &[SIDES[0].2, SIDES[1].2],
    &[OPPONENTS[0].2, OPPONENTS[1].2],
    &[OPPONENTS[2].2, OPPONENTS[3].2],
    &[OPPONENTS[4].2],
    &[START],
];

/// Frames until an arrow key starts to repeat and between repetitions.
const KEY_HOLD: u32 = 10;
const KEY_REPEAT: u32 = 3;

/// Number of frames before the search starts. It blocks the screen, so the last move must be there.
const BOT_DELAY: u32 = 3;

struct Game {
    setup: Setup,
    /// Current game or None in the menu.
    session: Option<Session>,
    bot_delay: u32,
    /// The last command came from the keyboard, so show which element has the focus.
    uses_keyboard: bool,
    /// Row and column of the focus in [MENU_ROWS].
    menu_focus: (usize, usize),
    /// Column and row of the focus in the board.
    board_focus: (i32, i32),
}

impl Game {
    fn new() -> Self {
        Self {
            setup: Setup {
                side: Player::B,
                opponent: Opponent::Bot(Level::Easy),
            },
            session: None,
            bot_delay: BOT_DELAY,
            uses_keyboard: false,
            menu_focus: (MENU_ROWS.len() - 1, 0),
            board_focus: (5, 5),
        }
    }

    /// Handle arrows, Enter or Space to choose, U to undo, and M to return to the menu.
    fn update_keyboard(&mut self, pyxel: &mut Pyxel) {
        let mut step = (0, 0);
        for (key, dx, dy) in [
            (pyxel::KEY_LEFT, -1, 0),
            (pyxel::KEY_RIGHT, 1, 0),
            (pyxel::KEY_UP, 0, 1),
            (pyxel::KEY_DOWN, 0, -1),
        ] {
            if pyxel.btnp(key, Some(KEY_HOLD), Some(KEY_REPEAT)) {
                step = (step.0 + dx, step.1 + dy);
            }
        }
        let mut is_pressed = |keys: &[u32]| keys.iter().any(|&key| pyxel.btnp(key, None, None));
        let choose = is_pressed(&[pyxel::KEY_RETURN, pyxel::KEY_KP_ENTER, pyxel::KEY_SPACE]);
        let undo = is_pressed(&[pyxel::KEY_U, pyxel::KEY_BACKSPACE]);
        let menu = is_pressed(&[pyxel::KEY_M]);
        if step == (0, 0) && !(choose || undo || menu) {
            return;
        }
        self.uses_keyboard = true;

        if self.session.is_none() {
            self.move_menu_focus(step);
            if choose {
                self.touch(self.menu_focus_rect().center());
            }
        } else if menu {
            self.touch(MENU.center());
        } else if undo {
            self.touch(UNDO.center());
        } else {
            let (x, y) = self.board_focus;
            self.board_focus = ((x + step.0).clamp(0, 10), (y + step.1).clamp(0, 10));
            if choose {
                if let Some(session) = &mut self.session {
                    session.touch(self.board_focus.into());
                }
            }
        }
    }

    fn menu_focus_rect(&self) -> Rect {
        let (row, col) = self.menu_focus;
        MENU_ROWS[row][col]
    }

    fn move_menu_focus(&mut self, (dx, dy): (i32, i32)) {
        // The choice of sides is hidden when there is no bot
        let first_row = (self.setup.opponent == Opponent::Human) as i32;
        let (row, col) = self.menu_focus;
        let row = (row as i32 - dy).clamp(first_row, MENU_ROWS.len() as i32 - 1) as usize;
        let col = (col as i32 + dx).clamp(0, MENU_ROWS[row].len() as i32 - 1) as usize;
        self.menu_focus = (row, col);
    }

    fn touch(&mut self, point: (i32, i32)) {
        let Some(session) = &mut self.session else {
            self.touch_menu(point);
            return;
        };
        if MENU.contains(point) {
            self.session = None;
        } else if UNDO.contains(point) {
            session.undo();
        } else if let Some(pos) = cell_at(point) {
            session.touch(pos);
        }
        self.bot_delay = BOT_DELAY;
    }

    fn touch_menu(&mut self, point: (i32, i32)) {
        if let Some((side, ..)) = SIDES.iter().find(|(.., rect)| rect.contains(point)) {
            self.setup.side = *side;
        }
        if let Some((opponent, ..)) = OPPONENTS.iter().find(|(.., rect)| rect.contains(point)) {
            self.setup.opponent = *opponent;
        }
        if START.contains(point) {
            self.session = Some(Session::new(self.setup));
            self.bot_delay = BOT_DELAY;
        }
    }

    fn draw_menu(&self, pyxel: &Pyxel) {
        draw_piece(pyxel, 48.0, 22.0, Piece::Attacker);
        draw_centered(pyxel, CENTER, 20, "HNEFATAFL", COLOR_YELLOW);
        draw_piece(pyxel, 132.0, 22.0, Piece::King);
        draw_centered(pyxel, CENTER, 34, "Copenhagen rules", COLOR_GRAY);

        let has_bot = self.setup.opponent != Opponent::Human;
        if has_bot {
            draw_centered(pyxel, CENTER, 52, "Play as", COLOR_WHITE);
            for (side, label, rect) in SIDES {
                draw_button(pyxel, rect, label, side == self.setup.side);
            }
        }
        draw_centered(pyxel, CENTER, 100, "Opponent", COLOR_WHITE);
        for (opponent, label, rect) in OPPONENTS {
            draw_button(pyxel, rect, label, opponent == self.setup.opponent);
        }
        draw_button(pyxel, START, "START", true);
        if self.uses_keyboard {
            draw_focus_rect(pyxel, self.menu_focus_rect());
        }
    }
}

fn draw_status(pyxel: &Pyxel, session: &Session) {
    let board = session.board();
    let side = |player| match player {
        Player::A => "Attackers",
        Player::B => "Defenders",
    };
    let status = match (board.outcome(), session.end_reason()) {
        (Some(Outcome::WonBy(player)), Some(reason)) => format!("{} win: {}", side(player), reason),
        (Some(_), _) => "Draw".to_owned(),
        (None, _) if session.is_bot_turn() => format!("{}: thinking...", side(board.next_player())),
        (None, _) => format!("{} to move", side(board.next_player())),
    };
    draw_centered(pyxel, CENTER, 4, &status, COLOR_YELLOW);

    let count = |piece| {
        board
            .pieces()
            .items()
            .filter(|&(_, p)| p == Some(piece))
            .count()
    };
    let pieces = format!(
        "Attackers {}/24   Defenders {}/12",
        count(Piece::Attacker),
        count(Piece::Defender)
    );
    draw_centered(pyxel, CENTER, 13, &pieces, COLOR_GRAY);
}

impl PyxelCallback for &mut Game {
    fn update(&mut self, pyxel: &mut Pyxel) {
        if pyxel.btnp(pyxel::MOUSE_BUTTON_LEFT, None, None) {
            self.uses_keyboard = false;
            self.touch((pyxel.mouse_x, pyxel.mouse_y));
            return;
        }
        self.update_keyboard(pyxel);
        let Some(session) = &mut self.session else {
            return;
        };
        if session.is_bot_turn() {
            if self.bot_delay == 0 {
                session.play_bot();
                self.bot_delay = BOT_DELAY;
            } else {
                self.bot_delay -= 1;
            }
        }
    }

    fn draw(&mut self, pyxel: &mut Pyxel) {
        pyxel.cls(COLOR_BLACK);
        let Some(session) = &self.session else {
            self.draw_menu(pyxel);
            return;
        };
        draw_status(pyxel, session);
        draw_session(pyxel, session);
        let (undo, menu) = match self.uses_keyboard {
            true => ("Undo (U)", "Menu (M)"),
            false => ("Undo", "Menu"),
        };
        if self.uses_keyboard {
            draw_focus(pyxel, self.board_focus.into());
        }
        if session.can_undo() {
            draw_button(pyxel, UNDO, undo, false);
        }
        draw_button(pyxel, MENU, menu, session.board().is_done());
    }
}

fn main() {
    let is_web = cfg!(target_os = "emscripten");
    // The page scales the canvas, so use enough pixels for screens with high density
    let scale = is_web.then_some(6);
    // There is no window to close in the browser
    let quit_key = is_web.then_some(pyxel::KEY_UNKNOWN);

    // In the browser, the main loop leaves this function before the end of the game
    let pyxel = Box::leak(Box::new(pyxel::init(
        WIDTH,
        HEIGHT,
        Some("Hnefatafl"),
        Some(30),
        quit_key,
        scale,
        None,
        None,
    )));
    pyxel.mouse(!is_web);
    pyxel.run(Box::leak(Box::new(Game::new())));
}
