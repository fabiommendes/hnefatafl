use std::num::ParseIntError;

use crate::math::Coords;

pub enum IndexingError {
    OutOfBounds(Coords),
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum MoveError {
    RivalPiece,
    InvalidPosition,
    EmptyCell,
    GameHasEnded,
    HasObstacle(Coords),
}

#[derive(Clone, Debug)]
pub enum ParseMoveError {
    ParseX,
    ParseY(ParseIntError),
    ParseDirection,
    ParseSteps(ParseIntError),
}
