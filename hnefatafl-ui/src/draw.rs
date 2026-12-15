//! Drawing primitives. All sizes are in pixels of the virtual screen.
use board_game::games::hnefatafl::*;
use pyxel::{
    Color, Pyxel, COLOR_BLACK, COLOR_BROWN, COLOR_DARK_BLUE, COLOR_GRAY, COLOR_GREEN, COLOR_LIME,
    COLOR_NAVY, COLOR_ORANGE, COLOR_PEACH, COLOR_RED, COLOR_WHITE, COLOR_YELLOW, FONT_HEIGHT,
    FONT_WIDTH,
};

use crate::Session;

pub const WIDTH: u32 = 180;
pub const HEIGHT: u32 = 240;

/// Size of each cell including the line that separates it from the next one.
const STEP: i32 = 16;
const BOARD_X: i32 = 1;
const BOARD_Y: i32 = 22;
const N: i32 = 11;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

impl Rect {
    pub const fn new(x: i32, y: i32, width: i32, height: i32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    pub const fn center(&self) -> (i32, i32) {
        (self.x + self.width / 2, self.y + self.height / 2)
    }

    pub fn contains(&self, (x, y): (i32, i32)) -> bool {
        (self.x..self.x + self.width).contains(&x) && (self.y..self.y + self.height).contains(&y)
    }
}

/// Cell of the board in the given position of the screen.
pub fn cell_at((x, y): (i32, i32)) -> Option<Coord<11>> {
    let col = (x - BOARD_X).div_euclid(STEP);
    let row = N - 1 - (y - BOARD_Y).div_euclid(STEP);
    let is_valid = (0..N).contains(&col) && (0..N).contains(&row);
    is_valid.then(|| (col, row).into())
}

/// Top left pixel of the cell. The first row is in the bottom of the screen.
fn cell_origin(pos: Coord<11>) -> (i32, i32) {
    let (col, row): (i32, i32) = pos.into();
    (BOARD_X + col * STEP, BOARD_Y + (N - 1 - row) * STEP)
}

pub fn draw_session(pyxel: &Pyxel, session: &Session) {
    let board = session.board();
    let size = (N * STEP + 1) as f64;
    pyxel.rect(BOARD_X as f64, BOARD_Y as f64, size, size, COLOR_BROWN);

    let destinations = session.destinations();
    for (pos, piece) in board.pieces().items() {
        let (x, y) = cell_origin(pos);
        let color = if session.selected() == Some(pos) {
            COLOR_LIME
        } else if session
            .last_move()
            .map_or(false, |mv| mv.start() == pos || mv.end() == pos)
        {
            COLOR_YELLOW
        } else if board.is_forbidden_for_pieces(pos) {
            COLOR_ORANGE
        } else {
            COLOR_PEACH
        };
        let side = (STEP - 1) as f64;
        pyxel.rect((x + 1) as f64, (y + 1) as f64, side, side, color);

        let (x, y) = ((x + STEP / 2) as f64, (y + STEP / 2) as f64);
        match piece {
            Some(piece) => draw_piece(pyxel, x, y, piece),
            None if destinations.contains(&pos) => pyxel.circ(x, y, 2.0, COLOR_GREEN),
            None => (),
        }
    }
}

/// Besides the color, each piece has a different mark.
pub fn draw_piece(pyxel: &Pyxel, x: f64, y: f64, piece: Piece) {
    let (fill, border) = match piece {
        Piece::Attacker => (COLOR_NAVY, COLOR_BLACK),
        Piece::Defender => (COLOR_WHITE, COLOR_BLACK),
        Piece::King => (COLOR_WHITE, COLOR_BLACK),
    };
    pyxel.circ(x, y, 6.0, border);
    pyxel.circ(x, y, 5.0, fill);
    match piece {
        Piece::Attacker => pyxel.circb(x, y, 2.0, COLOR_GRAY),
        Piece::Defender => (),
        Piece::King => {
            pyxel.rect(x - 1.0, y - 4.0, 3.0, 9.0, COLOR_DARK_BLUE);
            pyxel.rect(x - 4.0, y - 1.0, 9.0, 3.0, COLOR_DARK_BLUE);
        }
    }
}

/// Mark the cell that receives the commands of the keyboard.
pub fn draw_focus(pyxel: &Pyxel, pos: Coord<11>) {
    let (x, y) = cell_origin(pos);
    draw_focus_rect(pyxel, Rect::new(x, y, STEP + 1, STEP + 1));
}

/// Border of the element that receives the commands of the keyboard.
pub fn draw_focus_rect(pyxel: &Pyxel, rect: Rect) {
    for i in 0..2 {
        let (x, y) = ((rect.x + i) as f64, (rect.y + i) as f64);
        let (width, height) = ((rect.width - 2 * i) as f64, (rect.height - 2 * i) as f64);
        pyxel.rectb(x, y, width, height, COLOR_RED);
    }
}

pub fn draw_button(pyxel: &Pyxel, rect: Rect, label: &str, is_active: bool) {
    let (background, color) = match is_active {
        true => (COLOR_YELLOW, COLOR_BLACK),
        false => (COLOR_NAVY, COLOR_WHITE),
    };
    let (x, y) = (rect.x as f64, rect.y as f64);
    let (width, height) = (rect.width as f64, rect.height as f64);
    pyxel.rect(x, y, width, height, background);
    pyxel.rectb(x, y, width, height, COLOR_GRAY);
    let dy = (rect.height - FONT_HEIGHT as i32 + 1) / 2;
    draw_centered(pyxel, rect.x + rect.width / 2, rect.y + dy, label, color);
}

pub fn draw_centered(pyxel: &Pyxel, x: i32, y: i32, text: &str, color: Color) {
    let width = text.len() as i32 * FONT_WIDTH as i32 - 1;
    pyxel.text((x - width / 2) as f64, y as f64, text, color);
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn cells_match_screen_positions() {
        for pos in Coord::<11>::all() {
            let (x, y) = cell_origin(pos);
            assert_eq!(cell_at((x, y)), Some(pos));
            assert_eq!(cell_at((x + STEP - 1, y + STEP - 1)), Some(pos));
        }
        assert_eq!(cell_at((BOARD_X - 1, BOARD_Y)), None);
        assert_eq!(cell_at((BOARD_X, BOARD_Y - 1)), None);
        assert_eq!(cell_at((BOARD_X, BOARD_Y + N * STEP)), None);
    }
}
