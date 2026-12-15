use std::f64::INFINITY;

use super::bot::Bot;
use crate::{
    game::{action::Move, board::Board, player::PlayerKind},
    utils::env::CORNER_POSITIONS,
    utils::report::Report,
};
use rand::{rngs::ThreadRng, seq::SliceRandom};

pub fn new_attacker_bot() -> impl Bot {
    let params = AttackerParams::new();
    params.build_bot()
}

pub fn new_defender_bot() -> impl Bot {
    EagerBot::new(defender_fitness)
}

pub trait FitnessBotBuilder: Clone {
    fn compute(&self, game: &Board) -> f64;

    fn build_bot(self) -> EagerBot<impl Fn(&Board) -> f64> {
        let fitness = move |game: &Board| self.compute(game);
        return EagerBot::new(Box::new(fitness));
    }
}

/// Weights for different considerations for an attack bot.
///
/// The base scoring is one for each attacking piece on board. All
/// other weights compute scoring relative to this metric.
#[derive(Clone, Copy, Debug)]
pub struct AttackerParams {
    pub w_defender_pieces: f64,
    pub w_attacking_king: f64,
    pub w_blocking_corners: f64,
    pub w_blockades: f64,
}

impl AttackerParams {
    pub fn new() -> Self {
        AttackerParams {
            w_attacking_king: 2.0,
            w_blockades: 0.25,
            w_blocking_corners: 2.0,
            w_defender_pieces: 1.5,
        }
    }

    pub fn report_weights(&self) {
        let mut report = Report::new();
        report.update("Own pieces (w)", 1.0);
        report.update("Rival pieces (w)", self.w_defender_pieces);
        report.update("Pieces attacking king (w)", self.w_attacking_king);
        report.update("Blocking corners (w)", self.w_blockades);
    }
    pub fn report_game_state(&self, game: &Board) {
        let mut report = Report::new();
        report.update("Own pieces (n)", game.n_attackers());
        report.update("Rival pieces (n)", game.n_defenders());
        // report.update("# pieces attacking king", self.w_attacking_king);
        // report.update("# blocking corners", self.w_blockades);
    }
}

impl FitnessBotBuilder for AttackerParams {
    fn compute(&self, game: &Board) -> f64 {
        // Baseline fitness
        match game.winner() {
            Some(PlayerKind::Attacker) => return INFINITY,
            Some(PlayerKind::Defender) => return -INFINITY,
            _ => {}
        }

        let mut score = 0.0;

        // Compute fitness with the corresponding weights
        score += game.n_attackers() as f64;
        if self.w_defender_pieces != 0.0 {
            score += (game.n_defenders() as f64) * self.w_defender_pieces;
        }
        if self.w_attacking_king != 0.0 {
            let n_attacking_king = game.n_adjacent_attackers(game.king_position().unwrap());
            score += (n_attacking_king as f64) * self.w_attacking_king;
        }
        if self.w_blockades != 0.0 {
            let mut counter = 0;
            for pos in game.iter_attacking_pieces() {
                counter += game.n_adjacent_attackers(pos);
            }
            score += (counter as f64) * self.w_blockades;
        }
        if self.w_blocking_corners != 0.0 {
            let mut counter = 0;
            for (pos, _) in game.iter_corners() {
                counter += game.n_adjacent_attackers(pos);
            }
            score += (counter as f64) * self.w_blocking_corners;
        }

        return score;
    }
}

fn defender_fitness(game: &Board) -> f64 {
    match game.winner() {
        Some(PlayerKind::Attacker) => return -INFINITY,
        Some(PlayerKind::Defender) => return INFINITY,
        _ => {}
    }

    let mut score = 2.0 * game.n_defenders() as f64 - game.n_attackers() as f64;

    let pos = game.king_position().unwrap();
    score -= CORNER_POSITIONS
        .into_iter()
        .map(|corner| corner.cab_distance(pos))
        .min()
        .unwrap() as f64;

    return score;
}

impl<F> Bot for EagerBot<F>
where
    F: Fn(&Board) -> f64,
{
    fn propose_move(&mut self, game: &Board) -> Move {
        let mut best_moves: Vec<Move> = Vec::new();
        let mut best_fitness = -INFINITY;
        let compute_fitness = &self.fitness;
        let mut n_moves = 0;

        for new_move in game.iter_valid_attacker_moves() {
            let mut checkpoint = game.clone();

            if checkpoint.play_move(new_move).is_err() {
                continue;
            };
            let new_fitness = compute_fitness(&checkpoint);
            if new_fitness > best_fitness {
                best_fitness = new_fitness;
                best_moves.clear();
                best_moves.push(new_move);
            } else if new_fitness == best_fitness {
                best_moves.push(new_move);
            }
            n_moves += 1;
        }
        return best_moves
            .choose(&mut self.rng)
            .copied()
            .unwrap_or_else(|| {
                println!("ERROR after {} moves", n_moves);
                println!("{}", game);
                panic!();
            });
    }
}
