use super::bot::Bot;
use crate::game::{action::Move, board::Board, player::PlayerKind};
use rand::{rngs::ThreadRng, seq::IteratorRandom};

pub struct RandomBot<R> {
    rng: R,
}

impl RandomBot<ThreadRng> {
    pub fn new() -> Self {
        RandomBot {
            rng: rand::thread_rng(),
        }
    }
}

impl<R: rand::Rng> Bot for RandomBot<R> {
    fn propose_move(&mut self, game: &Board) -> Move {
        match game.current_player() {
            PlayerKind::Attacker => game
                .iter_valid_attacker_moves()
                .choose(&mut self.rng)
                .unwrap(),
            PlayerKind::Defender => game
                .iter_valid_defender_moves()
                .choose(&mut self.rng)
                .unwrap(),
        }
    }
}
