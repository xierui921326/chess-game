// 发给前端的棋盘视图（军棋暗子会隐藏类型）
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use super::{BoardState, Piece, PieceType, Player, Position};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ClientPiece {
    pub face_up: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub player: Option<Player>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub piece_type: Option<PieceType>,
}

impl ClientPiece {
    pub fn revealed(piece: &Piece) -> Self {
        Self {
            face_up: true,
            player: Some(piece.player),
            piece_type: Some(piece.piece_type),
        }
    }

    pub fn hidden() -> Self {
        Self {
            face_up: false,
            player: None,
            piece_type: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ClientBoardState {
    pub pieces: HashMap<String, ClientPiece>,
    pub current_player: Player,
    pub move_history: Vec<super::Move>,
}

impl ClientBoardState {
    pub fn from_xiangqi(board: &BoardState) -> Self {
        let pieces = board
            .pieces
            .iter()
            .map(|(pos, piece)| (format!("{},{}", pos.row, pos.col), ClientPiece::revealed(piece)))
            .collect();

        Self {
            pieces,
            current_player: board.current_player,
            move_history: board.move_history.clone(),
        }
    }

    pub fn from_junqi(board: &BoardState, revealed: &HashSet<Position>) -> Self {
        let pieces = board
            .pieces
            .iter()
            .map(|(pos, piece)| {
                let key = format!("{},{}", pos.row, pos.col);
                let client_piece = if revealed.contains(pos) {
                    ClientPiece::revealed(piece)
                } else {
                    ClientPiece::hidden()
                };
                (key, client_piece)
            })
            .collect();

        Self {
            pieces,
            current_player: board.current_player,
            move_history: board.move_history.clone(),
        }
    }
}
