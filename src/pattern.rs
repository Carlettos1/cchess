use serde::{Deserialize, Serialize};

use crate::{board::Board, piece::PieceData, Color, Pos, SubDirection};

pub fn pawn_move(board: &Board, color: &Color, from: &Pos, to: &Pos) -> bool {
    let (next, next2) = match color {
        Color::White => (from.shift(0, 1), from.shift(0, 2)),
        Color::Black => (from.shift(0, -1), from.shift(0, -2)),
    };
    if to == &next {
        true
    } else {
        to == &next2 && next.map(|n| board.is_empty(&n)).unwrap_or_default()
    }
}

pub fn pawn_take(_board: &Board, color: &Color, from: &Pos, to: &Pos) -> bool {
    let (left, right) = match color {
        Color::White => (from.shift(-1, 1), from.shift(1, 1)),
        Color::Black => (from.shift(-1, -1), from.shift(1, -1)),
    };
    to == &left || to == &right
}

pub fn blockeable_cross(
    board: &Board,
    from: &Pos,
    to: &Pos,
    color: &Color,
    range: usize,
    atk_strength: usize,
) -> bool {
    let Pos { x, y } = from.abs_diff(to);
    if x != 0 && y != 0 {
        return false;
    }
    if x + y > range {
        return false;
    }
    let signx = to.x.cmp(&from.x) as isize;
    let signy = to.y.cmp(&from.y) as isize;
    board
        .ray_cast(from, Some(range), &(signx, signy), |t| {
            t.piece.is_impenetrable(&atk_strength) && !t.is_controlled_by(color)
        })
        .contains(to)
}

pub fn magician_move(from: &Pos, to: &Pos) -> bool {
    let Pos { x, y } = from.abs_diff(to);
    x == y && x <= 2
}

pub fn structure_move(from: &Pos, to: &Pos) -> bool {
    let Pos { x, y } = from.abs_diff(to);
    (x == 0 && y == 1) || (x == 1 && y == 0)
}

pub fn crazy_pawn(board: &Board, from: &Pos, to: &Pos) -> bool {
    let subdirection = match (board.rng.movement() * 8.0).floor() as usize {
        0 => SubDirection::N,
        1 => SubDirection::NE,
        2 => SubDirection::E,
        3 => SubDirection::SE,
        4 => SubDirection::S,
        5 => SubDirection::SW,
        6 => SubDirection::W,
        7 => SubDirection::NW,
        _ => panic!("Non 0..8 random number range in crazy pawn movement"),
    };
    to == &from.subdirection_shift(&subdirection)
        || to
            == &from
                .subdirection_shift(&subdirection)
                .and_then(|pos| pos.subdirection_shift(&subdirection))
}

pub fn super_pawn_move(board: &Board, color: &Color, from: &Pos, to: &Pos) -> bool {
    for i in [-1, 0, 1] {
        let (next, next2) = match color {
            Color::White => (from.shift(i, 1), from.shift(i, 2)),
            Color::Black => (from.shift(i, -1), from.shift(i, -2)),
        };
        if to == &next || to == &next2 && next.map(|n| board.is_empty(&n)).unwrap_or_default() {
            return true;
        }
    }
    false
}

pub fn super_pawn_take(_board: &Board, color: &Color, from: &Pos, to: &Pos) -> bool {
    let (left, right, front) = match color {
        Color::White => (from.shift(-1, 1), from.shift(1, 1), from.shift(0, 1)),
        Color::Black => (from.shift(-1, -1), from.shift(1, -1), from.shift(0, -1)),
    };
    to == &left || to == &right || to == &front
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub enum Pattern {
    /// Legacy pawn rules, including the clear intermediate square for a double move.
    PawnMove,
    SuperPawnMove,
    SuperPawnTake,
    RandomForward,
    DiagonalLeap {
        distance: u8,
    },
    BlockableCross {
        range: u8,
    },
    Any(Vec<Pattern>),
    All(Vec<Pattern>),
    Step {
        offsets: Vec<SubDirection>,
    },
    /// Sugar for when Step is in all subdirections.
    FullStep,
    Ray {
        subdirections: Vec<SubDirection>,
        min_distance: u8,
        max_distance: Option<u8>,
    },
    /// Sugar for when Ray is min=0, max=None
    InfiniteRay {
        subdirections: Vec<SubDirection>,
    },
    Leap {
        offsets: Vec<(i8, i8)>,
    },
    /// Sugar for when Leap's offset is repeated across axes.
    /// Example: SymmetricalLeap with (1,2) turns into Leap with
    /// (1,2),(2,1),(-1,2),(-2,1),(1,-2),(2,-1),(-1,-2),(-2,-1),
    SymmetricalLeap {
        offsets: Vec<(u8, u8)>,
    },
    AreaSquare {
        half_size: u8,
    },
    AreaCircle {
        radius: u8,
    },
    // forward, definition of forward changes by color.
    Forward {
        distance: u8,
    },
    /// This pattern is 1 to each forward-diagonal and distance forward
    /// Pawn's take has distance = 0, because only searches for the diagonals that move him forward
    /// For example, if distance = 3, it would search for, in relative coordinates (considering x=0,y=0, and forward is +y):
    /// (1,1),(1,2),(1,3),(1,4) and (-1,1),(-1,2),(-1,3),(-1,4).
    ForwardDiagonal {
        distance: u8,
    },
}

impl Pattern {
    pub fn matches(&self, board: &Board, data: &PieceData, from: &Pos, to: &Pos) -> bool {
        let Pos { x, y } = from.abs_diff(to);
        match self {
            Self::PawnMove => pawn_move(board, &data.color, from, to),
            Self::SuperPawnMove => super_pawn_move(board, &data.color, from, to),
            Self::SuperPawnTake => super_pawn_take(board, &data.color, from, to),
            Self::RandomForward => crazy_pawn(board, from, to),
            Self::DiagonalLeap { distance } => x == y && x <= usize::from(*distance),
            Self::BlockableCross { range } => blockeable_cross(
                board,
                from,
                to,
                &data.color,
                usize::from(*range),
                data.get_strength(),
            ),
            Self::Any(patterns) => patterns
                .iter()
                .any(|pattern| pattern.matches(board, data, from, to)),
            Self::All(patterns) => patterns
                .iter()
                .all(|pattern| pattern.matches(board, data, from, to)),
            Self::Step { offsets } => offsets
                .iter()
                .any(|direction| to == &from.subdirection_shift(direction)),
            Self::FullStep => x < 2 && y < 2,
            Self::InfiniteRay { subdirections } => subdirections.iter().any(|direction| {
                board
                    .ray_cast_empty(from, None, &direction.into())
                    .contains(to)
            }),
            Self::Ray {
                subdirections,
                min_distance,
                max_distance,
            } => {
                x.max(y) >= usize::from(*min_distance)
                    && max_distance.is_none_or(|max| x.max(y) <= usize::from(max))
                    && subdirections.iter().any(|direction| {
                        board
                            .ray_cast_empty(from, max_distance.map(usize::from), &direction.into())
                            .contains(to)
                    })
            }
            Self::Leap { offsets } => offsets
                .iter()
                .any(|&(dx, dy)| to == &from.shift(isize::from(dx), isize::from(dy))),
            Self::SymmetricalLeap { offsets } => offsets.iter().any(|&(dx, dy)| {
                (x == usize::from(dx) && y == usize::from(dy))
                    || (y == usize::from(dx) && x == usize::from(dy))
            }),
            Self::AreaSquare { half_size } => x <= (*half_size).into() && y <= (*half_size).into(),
            Self::AreaCircle { radius } => {
                (x as u128).pow(2) + (y as u128).pow(2) <= u128::from(*radius).pow(2)
            }
            Self::Forward { distance } => {
                let sign = if data.color == Color::White { 1 } else { -1 };
                to == &from.shift(0, sign * isize::from(*distance))
            }
            Self::ForwardDiagonal { distance } => {
                let sign = if data.color == Color::White { 1 } else { -1 };
                (1..=usize::from(*distance) + 1).any(|dy| {
                    [-1, 1]
                        .iter()
                        .any(|&dx| to == &from.shift(dx, sign * dy as isize))
                })
            }
        }
    }
}

#[cfg(test)]
mod test {}
