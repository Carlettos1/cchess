use crate::prelude::*;

impl CChess {
    pub fn cell_info(&self, pos: Pos) -> CellInfo<'_> {
        CellInfo {
            piece: self.board.get(&pos).and_then(|tile| match &tile.piece {
                Piece::None => None,
                piece => Some(piece),
            }),

            selected: self.selected == Some(pos.clone()),
            move_target: self.moves.contains(&pos),
            take_target: self.takes.contains(&pos),
            attack_target: self.attacks.contains(&pos),
            ability_target: self.abilities.contains(&pos),
        }
    }
}

pub struct CellInfo<'a> {
    pub piece: Option<&'a Piece>,
    pub selected: bool,
    pub move_target: bool,
    pub take_target: bool,
    pub attack_target: bool,
    pub ability_target: bool,
}
