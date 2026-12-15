use std::io::{self, Write};

use crate::game::{action::Move, game::Game};

use super::bot::Bot;

#[derive(Copy, Clone, Debug, Default)]
pub struct AskHuman {}
impl AskHuman {
    pub fn new() -> Self {
        AskHuman {}
    }
}

impl Bot for AskHuman {
    fn propose_move(&mut self, game: &Game) -> Option<Move> {
        println!("{}", game);
        let mv = ask_move();
        if game.is_valid_move(mv) {
            Some(mv)
        } else {
            println!("Ilegal move 😥");
            self.propose_move(game)
        }
    }
}

fn ask_move() -> Move {
    let mut input = String::new();
    print!("MOVE: ");
    io::stdout().flush().unwrap();
    match std::io::stdin().read_line(&mut input) {
        Ok(_) => match str::parse(&input) {
            Ok(mv) => mv,
            _ => {
                println!("Invalid input!");
                ask_move()
            }
        },
        _ => {
            println!("Invalid input!");
            ask_move()
        }
    }
}
