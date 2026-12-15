use hnefatafl::{
    game::Board,
    math::{xy, Pos},
};
use macroquad::{
    miniquad::conf::{LinuxBackend, Platform},
    prelude::*,
};

fn window_conf() -> Conf {
    Conf {
        window_title: "Hnefatafl".to_owned(),
        fullscreen: true,
        platform: Platform {
            // linux_backend: LinuxBackend::X11Only,
            linux_x11_gl: miniquad::conf::LinuxX11Gl::EGLOnly,
            ..Default::default()
        },
        ..Default::default()
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Style {
    color_background: Color,
    color_board_border: Color,
    color_board_gap: Color,
    color_empty_cell: Color,
    color_attacker: Color,
    color_defender: Color,
    color_king: Color,
    size_board_border: u32,
    size_cell: u32,
    size_cell_gap: u32,
}

impl Default for Style {
    fn default() -> Self {
        Style {
            color_attacker: RED,
            color_background: BLACK,
            color_board_border: DARKGRAY,
            color_board_gap: GRAY,
            color_defender: YELLOW,
            color_king: LIME,
            color_empty_cell: LIGHTGRAY,
            size_board_border: todo!(),
            size_cell_gap: 3,
            size_cell: 20,
        }
    }
}

pub struct BBox {
    origin: Pos,
    width: i32,
    height: i32,
}

trait Drawable {
    fn draw(&self, origin: Pos, style: &Style);
    fn bbox(&self) -> BBox;
}

impl Drawable for Board {
    fn draw(&self, origin: Pos, style: &Style) {
        let xx = origin.x as f32;
        let yy = origin.y as f32;

        // Large square that contains all cells
        let width = (11 * style.size_cell + 12 * style.size_cell_gap) as f32;
        draw_rectangle(
            xx,
            yy,
            width + 2.0 * style.size_board_border as f32,
            width + 2.0 * style.size_board_border as f32,
            style.color_board_border,
        );
        draw_rectangle(
            xx + style.size_board_border as f32,
            yy + style.size_board_border as f32,
            width,
            width,
            style.color_board_border,
        );
    }

    fn bbox(&self) -> BBox {
        todo!()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let style = Style::default();
    let board = Board::new();

    loop {
        clear_background(style.color_background);
        board.draw(xy(0, 0), &style);

        // draw_line(40.0, 40.0, 100.0, 200.0, 15.0, BLUE);
        // draw_rectangle(screen_width() / 2.0 - 60.0, 100.0, 120.0, 60.0, GREEN);
        // draw_circle(screen_width() - 30.0, screen_height() - 30.0, 15.0, YELLOW);
        // draw_text("HELLO", 20.0, 20.0, 30.0, DARKGRAY);

        next_frame().await
    }
}
