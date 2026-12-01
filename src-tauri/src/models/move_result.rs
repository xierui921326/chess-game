// MoveResult 结构体 - 表示移动操作的结果
use serde::{Deserialize, Serialize};
use super::{ClientBoardState, ClientPiece, GameStatus};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MoveResult {
    pub success: bool,
    pub new_board_state: ClientBoardState,
    pub game_status: GameStatus,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub captured_piece: Option<ClientPiece>,
}

impl MoveResult {
    pub fn new(
        success: bool,
        new_board_state: ClientBoardState,
        game_status: GameStatus,
        captured_piece: Option<ClientPiece>,
    ) -> Self {
        Self {
            success,
            new_board_state,
            game_status,
            captured_piece,
        }
    }
}
