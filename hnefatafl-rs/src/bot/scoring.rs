use std::cmp::Ordering;

use crate::game::{Game, Side};

use super::ScoringBot;

#[derive(Clone, Copy, Debug, Eq, PartialEq, PartialOrd, Ord)]
pub enum Score<M> {
    Defeat,
    Draw,
    Playing(M),
    Victory,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AttackMetrics {
    can_king_reach_corner: bool,
    is_king_vulnerable: bool,
    own_pieces: usize,
    rival_pieces: usize,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DefenseMetrics {
    is_king_vulnerable: bool,
    can_king_reach_corner: bool,
    own_pieces: usize,
    rival_pieces: usize,
}

type AttackScore = Score<AttackMetrics>;
type DefenseScore = Score<DefenseMetrics>;

impl AttackMetrics {
    fn to_cmp_tuple(&self) -> (bool, bool, i32) {
        (
            !self.can_king_reach_corner,
            self.is_king_vulnerable,
            self.own_pieces as i32 - 2 * self.rival_pieces as i32,
        )
    }

    pub fn from_board(board: &Game) -> Self {
        Self {
            can_king_reach_corner: board.can_king_reach_corner(),
            is_king_vulnerable: board.is_king_vulnerable(),
            own_pieces: board.n_attackers(),
            rival_pieces: board.n_defenders(),
        }
    }
}

impl DefenseMetrics {
    fn to_cmp_tuple(&self) -> (bool, bool, i32) {
        (
            !self.is_king_vulnerable,
            self.can_king_reach_corner,
            2 * self.own_pieces as i32 - self.rival_pieces as i32,
        )
    }

    pub fn from_board(board: &Game) -> Self {
        Self {
            can_king_reach_corner: board.can_king_reach_corner(),
            is_king_vulnerable: board.is_king_vulnerable(),
            own_pieces: board.n_defenders(),
            rival_pieces: board.n_attackers(),
        }
    }
}

impl PartialOrd for AttackMetrics {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for AttackMetrics {
    fn cmp(&self, other: &Self) -> Ordering {
        self.to_cmp_tuple().cmp(&other.to_cmp_tuple())
    }
}

impl PartialOrd for DefenseMetrics {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for DefenseMetrics {
    fn cmp(&self, other: &Self) -> Ordering {
        self.to_cmp_tuple().cmp(&other.to_cmp_tuple())
    }
}

pub fn attack_bot() -> ScoringBot<impl Fn(&Game) -> AttackScore, AttackScore> {
    let score = |board: &Game| match board.winner() {
        Some(Side::Attacker) => Score::Victory,
        Some(Side::Defender) => Score::Defeat,
        _ if board.is_stalled() => Score::Draw,
        _ => Score::Playing(AttackMetrics::from_board(board)),
    };

    ScoringBot::new_restricted(score, Side::Attacker)
}

pub fn defense_bot() -> ScoringBot<impl Fn(&Game) -> DefenseScore, DefenseScore> {
    let score = |board: &Game| match board.winner() {
        Some(Side::Defender) => Score::Victory,
        Some(Side::Attacker) => Score::Defeat,
        _ if board.is_stalled() => Score::Draw,
        _ => Score::Playing(DefenseMetrics::from_board(board)),
    };

    ScoringBot::new_restricted(score, Side::Defender)
}
