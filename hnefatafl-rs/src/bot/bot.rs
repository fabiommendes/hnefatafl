use std::marker::PhantomData;

use crate::game::{action::Move, game::Game, Side};
use rand::{rngs::ThreadRng, seq::SliceRandom, Rng};

pub trait Bot {
    /// Return None if it can handle attackers or defenders or Some(Player) otherwise
    fn restrict_to(&self) -> Option<Side> {
        None
    }

    /// Propose a move or give up.
    ///
    /// In the later case, the engine will choose a move randomly.
    fn propose_move(&mut self, game: &Game) -> Option<Move>;
}

/// A simple bot that select a movement randomly
#[derive(Clone, Debug)]
pub struct RandomBot {
    rng: ThreadRng,
}

#[derive(Clone, Debug)]
pub struct ScoringBot<F, T> {
    scoring_function: F,
    restrict_to: Option<Side>,
    rng: ThreadRng,
    score: PhantomData<T>,
}

impl RandomBot {
    pub fn new() -> Self {
        RandomBot {
            rng: rand::thread_rng(),
        }
    }
}

impl Bot for RandomBot {
    fn propose_move(&mut self, board: &Game) -> Option<Move> {
        board.random_valid_move(&mut self.rng)
    }
}

impl<F, T> ScoringBot<F, T>
where
    F: (Fn(&Game) -> T),
    T: Ord,
{
    /// Create a new generalist bot from scoring function.
    pub fn new(func: F) -> ScoringBot<F, T> {
        ScoringBot {
            scoring_function: func,
            restrict_to: None,
            rng: rand::thread_rng(),
            score: PhantomData::default(),
        }
    }

    /// Create a new specialized bot (attacker or defender) from scoring function.
    pub fn new_restricted(func: F, kind: Side) -> ScoringBot<F, T> {
        ScoringBot {
            scoring_function: func,
            restrict_to: Some(kind),
            rng: rand::thread_rng(),
            score: PhantomData::default(),
        }
    }
}

impl<F, T> Bot for ScoringBot<F, T>
where
    F: (Fn(&Game) -> T),
    T: Ord,
{
    fn propose_move(&mut self, game: &Game) -> Option<Move> {
        let scoring_function = &self.scoring_function;
        let score = |mv| {
            let mut game_alt = game.clone();
            let _ = game_alt.play_move(mv, &mut ());
            scoring_function(&game_alt)
        };

        match game.current_player() {
            Side::Attacker => game
                .iter_valid_attacker_moves()
                .shuffle_max_by_key(&mut self.rng, score),
            Side::Defender => game
                .iter_valid_defender_moves()
                .shuffle_max_by_key(&mut self.rng, score),
        }
    }

    fn restrict_to(&self) -> Option<Side> {
        self.restrict_to
    }
}

trait ShuffleMaxBy: Iterator {
    fn shuffle_max_by_key<R: Rng, T: Ord>(
        &mut self,
        rng: &mut R,
        key: impl Fn(Self::Item) -> T,
    ) -> Option<Self::Item>;
}

impl<S: Iterator> ShuffleMaxBy for S
where
    S::Item: Copy,
{
    fn shuffle_max_by_key<R: Rng, T: Ord>(
        &mut self,
        rng: &mut R,
        key: impl Fn(Self::Item) -> T,
    ) -> Option<Self::Item> {
        let mut best_fit = Vec::new();
        match self.next() {
            None => None,
            Some(first) => {
                let best_score = key(first);
                best_fit.push(first);

                for item in self {
                    let new_score = key(item);

                    if new_score == best_score {
                        best_fit.push(item);
                    } else if new_score > best_score {
                        best_fit.clear();
                        best_fit.push(item);
                    } else {
                        continue;
                    }
                }
                let item = best_fit.choose(rng).copied();
                Some(item)?
            }
        }
    }
}
