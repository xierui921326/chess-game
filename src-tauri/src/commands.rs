// Tauri 命令模块
// 包含所有前端可调用的 Rust 命令

use crate::models::{ClientBoardState, GameStatus, MoveResult, Position, Piece};
use crate::game_session::{GAME_SESSION_MANAGER, GameType};
use crate::game_engine::{GameEngine, GameError, JunqiEngine};
use crate::ai::{AIEngine, Difficulty};
use crate::error_logger::log_error;
use serde::{Serialize, Deserialize};

/// 游戏状态响应结构体
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameStateResponse {
    pub game_id: String,
    pub board_state: ClientBoardState,
    pub game_status: GameStatus,
}

fn xiangqi_response(game_id: &str, engine: &crate::game_engine::XiangqiEngine) -> GameStateResponse {
    GameStateResponse {
        game_id: game_id.to_string(),
        board_state: ClientBoardState::from_xiangqi(engine.get_board_state()),
        game_status: engine.get_game_status(),
    }
}

fn junqi_response(game_id: &str, engine: &JunqiEngine) -> GameStateResponse {
    GameStateResponse {
        game_id: game_id.to_string(),
        board_state: engine.client_board_state(),
        game_status: engine.get_game_status(),
    }
}

fn captured_to_client(piece: Option<Piece>, engine: &JunqiEngine, pos: Position) -> Option<crate::models::ClientPiece> {
    piece.map(|p| {
        if engine.is_revealed(pos) {
            crate::models::ClientPiece::revealed(&p)
        } else {
            crate::models::ClientPiece::hidden()
        }
    })
}

/// 开始新游戏
/// 
/// # 参数
/// - `game_type`: 游戏类型（"xiangqi"/"象棋" 或 "junqi"/"军棋"）
/// - `difficulty`: AI 难度（"Easy"/"Medium"/"Hard"，默认 Medium）
/// 
/// # 返回
/// - 成功：返回游戏状态（包含游戏 ID、棋盘状态和游戏状态）
/// - 失败：返回错误消息
#[tauri::command]
pub fn start_new_game(
    game_type: String,
    difficulty: Option<String>,
) -> Result<GameStateResponse, String> {
    // 解析游戏类型
    let game_type_enum = match game_type.to_lowercase().as_str() {
        "xiangqi" | "象棋" => GameType::Xiangqi,
        "junqi" | "军棋" => GameType::Junqi,
        _ => {
            let error = GameError::InvalidInput {
                message: format!("不支持的游戏类型: {}", game_type),
            };
            log_error(&error, None);
            return Err(error.user_message());
        }
    };

    let difficulty_enum = parse_difficulty(difficulty.as_deref())?;

    // 创建新的游戏会话
    let game_id = GAME_SESSION_MANAGER
        .create_session(game_type_enum, difficulty_enum)
        .map_err(|e| {
            let error = GameError::IPCError { message: e };
            log_error(&error, None);
            error.user_message()
        })?;

    // 获取初始游戏状态
    let game_id_clone = game_id.clone();
    GAME_SESSION_MANAGER.with_session(&game_id, |session| {
        let response = match session {
            crate::game_session::GameSession::Xiangqi(engine) => {
                xiangqi_response(&game_id_clone, engine)
            }
            crate::game_session::GameSession::Junqi(engine) => {
                junqi_response(&game_id_clone, engine)
            }
        };

        Ok(response)
    }).map_err(|e| {
        let error = GameError::IPCError { message: e };
        log_error(&error, None);
        error.user_message()
    })
}

fn parse_difficulty(raw: Option<&str>) -> Result<Difficulty, String> {
    match raw.map(|s| s.to_ascii_lowercase()).as_deref() {
        None | Some("medium") | Some("normal") | Some("普通") => Ok(Difficulty::Medium),
        Some("easy") | Some("简单") => Ok(Difficulty::Easy),
        Some("hard") | Some("困难") => Ok(Difficulty::Hard),
        Some(other) => {
            let error = GameError::InvalidInput {
                message: format!("不支持的难度: {}", other),
            };
            log_error(&error, None);
            Err(error.user_message())
        }
    }
}

/// 获取指定位置棋子的合法走法
/// 
/// # 参数
/// - `game_id`: 游戏 ID
/// - `position`: 棋子位置
/// 
/// # 返回
/// - 成功：返回合法走法位置列表
/// - 失败：返回错误消息
#[tauri::command]
pub fn get_legal_moves(game_id: String, position: Position) -> Result<Vec<Position>, String> {
    GAME_SESSION_MANAGER.with_session(&game_id, |session| {
        match session {
            crate::game_session::GameSession::Xiangqi(engine) => {
                Ok(engine.get_legal_moves(position))
            }
            crate::game_session::GameSession::Junqi(engine) => {
                Ok(engine.get_legal_moves(position))
            }
        }
    }).map_err(|e| {
        let error = GameError::IPCError { message: e };
        log_error(&error, None);
        error.user_message()
    })
}

/// 执行玩家走法
/// 
/// # 参数
/// - `game_id`: 游戏 ID
/// - `from`: 起始位置
/// - `to`: 目标位置
/// 
/// # 返回
/// - 成功：返回 MoveResult（含新棋盘状态与游戏状态）
/// - 失败：返回错误消息
#[tauri::command]
pub fn make_player_move(game_id: String, from: Position, to: Position) -> Result<MoveResult, String> {
    GAME_SESSION_MANAGER.with_session_mut(&game_id, |session| {
        match session {
            crate::game_session::GameSession::Xiangqi(engine) => {
                let board_state = engine.get_board_state().clone();
                let captured = board_state.pieces.get(&to).cloned();
                engine.make_move(from, to)
                    .map_err(|e| {
                        log_error(&e, Some(&board_state));
                        e.user_message()
                    })?;
                Ok(MoveResult::new(
                    true,
                    ClientBoardState::from_xiangqi(engine.get_board_state()),
                    engine.get_game_status(),
                    captured.map(|p| crate::models::ClientPiece::revealed(&p)),
                ))
            }
            crate::game_session::GameSession::Junqi(engine) => {
                let board_state = engine.get_board_state().clone();
                let captured = board_state.pieces.get(&to).cloned();
                engine.make_move(from, to)
                    .map_err(|e| {
                        log_error(&e, Some(&board_state));
                        e.user_message()
                    })?;
                Ok(MoveResult::new(
                    true,
                    engine.client_board_state(),
                    engine.get_game_status(),
                    captured_to_client(captured, engine, to),
                ))
            }
        }
    }).map_err(|e| {
        let error = GameError::IPCError { message: e };
        log_error(&error, None);
        error.user_message()
    })
}

/// 执行 AI 走法
/// 
/// # 参数
/// - `game_id`: 游戏 ID
/// 
/// # 返回
/// - 成功：返回 MoveResult（含新棋盘状态与游戏状态）
/// - 失败：返回错误消息
#[tauri::command]
pub fn make_ai_move(game_id: String) -> Result<MoveResult, String> {
    let difficulty = GAME_SESSION_MANAGER
        .get_difficulty(&game_id)
        .unwrap_or(Difficulty::Medium);

    GAME_SESSION_MANAGER.with_session_mut(&game_id, |session| {
        match session {
            crate::game_session::GameSession::Xiangqi(engine) => {
                let ai = AIEngine::new(difficulty);
                
                // 计算最优走法
                let best_move = ai.calculate_best_move(engine)
                    .ok_or_else(|| {
                        let error = GameError::AIError {
                            message: "AI 无法找到合法走法".to_string(),
                        };
                        log_error(&error, Some(engine.get_board_state()));
                        error.user_message()
                    })?;
                
                // 执行走法
                let board_state = engine.get_board_state().clone();
                let captured = board_state.pieces.get(&best_move.to).cloned();
                engine.make_move(best_move.from, best_move.to)
                    .map_err(|e| {
                        log_error(&e, Some(&board_state));
                        e.user_message()
                    })?;
                
                Ok(MoveResult::new(
                    true,
                    ClientBoardState::from_xiangqi(engine.get_board_state()),
                    engine.get_game_status(),
                    captured.map(|p| crate::models::ClientPiece::revealed(&p)),
                ))
            }
            crate::game_session::GameSession::Junqi(engine) => {
                let ai = AIEngine::new(difficulty);

                if let Some(best_move) = ai.calculate_best_move(engine) {
                    let board_state = engine.get_board_state().clone();
                    let captured = board_state.pieces.get(&best_move.to).cloned();
                    engine.make_move(best_move.from, best_move.to)
                        .map_err(|e| {
                            log_error(&e, Some(&board_state));
                            e.user_message()
                        })?;

                    return Ok(MoveResult::new(
                        true,
                        engine.client_board_state(),
                        engine.get_game_status(),
                        captured_to_client(captured, engine, best_move.to),
                    ));
                }

                if let Some(flip_pos) = engine.pick_flip_position() {
                    engine.flip_piece(flip_pos).map_err(|e| {
                        log_error(&e, Some(engine.get_board_state()));
                        e.user_message()
                    })?;

                    return Ok(MoveResult::new(
                        true,
                        engine.client_board_state(),
                        engine.get_game_status(),
                        None,
                    ));
                }

                let error = GameError::AIError {
                    message: "AI 无法找到合法走法".to_string(),
                };
                log_error(&error, Some(engine.get_board_state()));
                Err(error.user_message())
            }
        }
    }).map_err(|e| {
        let error = GameError::IPCError { message: e };
        log_error(&error, None);
        error.user_message()
    })
}

/// 军棋翻子
#[tauri::command]
pub fn flip_junqi_piece(game_id: String, position: Position) -> Result<MoveResult, String> {
    GAME_SESSION_MANAGER.with_session_mut(&game_id, |session| {
        match session {
            crate::game_session::GameSession::Junqi(engine) => {
                let board_state = engine.get_board_state().clone();
                engine.flip_piece(position).map_err(|e| {
                    log_error(&e, Some(&board_state));
                    e.user_message()
                })?;
                Ok(MoveResult::new(
                    true,
                    engine.client_board_state(),
                    engine.get_game_status(),
                    None,
                ))
            }
            _ => Err("只有军棋对局可以翻子".to_string()),
        }
    }).map_err(|e| {
        let error = GameError::IPCError { message: e };
        log_error(&error, None);
        error.user_message()
    })
}

/// 悔棋
/// 
/// # 参数
/// - `game_id`: 游戏 ID
/// 
/// # 返回
/// - 成功：返回悔棋后的游戏状态
/// - 失败：返回错误消息
#[tauri::command]
pub fn undo_move(game_id: String) -> Result<GameStateResponse, String> {
    GAME_SESSION_MANAGER.with_session_mut(&game_id, |session| {
        match session {
            crate::game_session::GameSession::Xiangqi(engine) => {
                let board_state = engine.get_board_state().clone();
                engine.undo_move()
                    .map_err(|e| {
                        log_error(&e, Some(&board_state));
                        e.user_message()
                    })?;
                Ok(xiangqi_response(&game_id, engine))
            }
            crate::game_session::GameSession::Junqi(engine) => {
                let board_state = engine.get_board_state().clone();
                engine.undo_move()
                    .map_err(|e| {
                        log_error(&e, Some(&board_state));
                        e.user_message()
                    })?;
                Ok(junqi_response(&game_id, engine))
            }
        }
    }).map_err(|e| {
        let error = GameError::IPCError { message: e };
        log_error(&error, None);
        error.user_message()
    })
}

/// 重新开始游戏
/// 
/// # 参数
/// - `game_id`: 游戏 ID
/// 
/// # 返回
/// - 成功：返回新游戏的游戏状态
/// - 失败：返回错误消息
#[tauri::command]
pub fn restart_game(game_id: String) -> Result<GameStateResponse, String> {
    GAME_SESSION_MANAGER.with_session_mut(&game_id, |session| {
        match session {
            crate::game_session::GameSession::Xiangqi(engine) => {
                // 创建新的象棋引擎
                *engine = crate::game_engine::XiangqiEngine::new_game();
                Ok(xiangqi_response(&game_id, engine))
            }
            crate::game_session::GameSession::Junqi(engine) => {
                *engine = crate::game_engine::JunqiEngine::new_game();
                Ok(junqi_response(&game_id, engine))
            }
        }
    }).map_err(|e| {
        let error = GameError::IPCError { message: e };
        log_error(&error, None);
        error.user_message()
    })
}


#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::Player;

    #[test]
    fn test_start_new_xiangqi_game() {
        let result = start_new_game("xiangqi".to_string(), None);
        assert!(result.is_ok());
        
        let response = result.unwrap();
        assert!(!response.game_id.is_empty());
        
        // 验证游戏会话已创建
        let session_result = GAME_SESSION_MANAGER.with_session(&response.game_id, |session| {
            assert_eq!(session.game_type(), GameType::Xiangqi);
            Ok(())
        });
        assert!(session_result.is_ok());
    }

    #[test]
    fn test_start_new_junqi_game() {
        let result = start_new_game("junqi".to_string(), None);
        assert!(result.is_ok());
        
        let response = result.unwrap();
        assert!(!response.game_id.is_empty());
        
        // 验证游戏会话已创建
        let session_result = GAME_SESSION_MANAGER.with_session(&response.game_id, |session| {
            assert_eq!(session.game_type(), GameType::Junqi);
            Ok(())
        });
        assert!(session_result.is_ok());
    }

    #[test]
    fn test_start_new_game_chinese_name() {
        // 测试中文游戏名称
        let result1 = start_new_game("象棋".to_string(), None);
        assert!(result1.is_ok());
        
        let result2 = start_new_game("军棋".to_string(), None);
        assert!(result2.is_ok());
    }

    #[test]
    fn test_start_new_game_case_insensitive() {
        // 测试大小写不敏感
        let result1 = start_new_game("XIANGQI".to_string(), None);
        assert!(result1.is_ok());
        
        let result2 = start_new_game("Junqi".to_string(), None);
        assert!(result2.is_ok());
    }

    #[test]
    fn test_start_new_game_invalid_type() {
        let result = start_new_game("invalid_game".to_string(), None);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("不支持的游戏类型"));
    }

    #[test]
    fn test_multiple_game_sessions() {
        // 测试可以创建多个游戏会话
        let r1 = start_new_game("xiangqi".to_string(), None).unwrap();
        let r2 = start_new_game("junqi".to_string(), None).unwrap();
        let r3 = start_new_game("xiangqi".to_string(), None).unwrap();
        let game_id1 = &r1.game_id;
        let game_id2 = &r2.game_id;
        let game_id3 = &r3.game_id;
        
        // 验证所有游戏 ID 都不同
        assert_ne!(game_id1, game_id2);
        assert_ne!(game_id1, game_id3);
        assert_ne!(game_id2, game_id3);
        
        // 验证所有会话都存在
        assert!(GAME_SESSION_MANAGER.with_session(game_id1, |_| Ok(())).is_ok());
        assert!(GAME_SESSION_MANAGER.with_session(game_id2, |_| Ok(())).is_ok());
        assert!(GAME_SESSION_MANAGER.with_session(game_id3, |_| Ok(())).is_ok());
    }

    #[test]
    fn test_get_legal_moves_xiangqi() {
        // 创建象棋游戏
        let game_id = start_new_game("xiangqi".to_string(), None).unwrap().game_id;
        
        // 获取红方马的合法走法（位置 (9, 1)）
        let result = get_legal_moves(game_id.clone(), Position { row: 9, col: 1 });
        assert!(result.is_ok());
        
        let moves = result.unwrap();
        // 马在初始位置应该有 2 个合法走法
        assert_eq!(moves.len(), 2);
    }

    #[test]
    fn test_get_legal_moves_invalid_game_id() {
        let result = get_legal_moves("invalid-id".to_string(), Position { row: 0, col: 0 });
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("游戏会话不存在"));
    }

    #[test]
    fn test_make_player_move_xiangqi() {
        // 创建象棋游戏
        let game_id = start_new_game("xiangqi".to_string(), None).unwrap().game_id;
        
        // 移动红方马：(9, 1) -> (7, 2)
        let result = make_player_move(
            game_id.clone(),
            Position { row: 9, col: 1 },
            Position { row: 7, col: 2 }
        );
        
        assert!(result.is_ok());
        let move_result = result.unwrap();
        assert!(move_result.success);
        let board_state = &move_result.new_board_state;
        
        // 验证马已经移动到新位置
        assert!(move_result.new_board_state.pieces.contains_key("7,2"));
        assert!(!move_result.new_board_state.pieces.contains_key("9,1"));
        
        // 验证轮到黑方
        assert_eq!(board_state.current_player, Player::Black);
    }

    #[test]
    fn test_make_player_move_illegal() {
        // 创建象棋游戏
        let game_id = start_new_game("xiangqi".to_string(), None).unwrap().game_id;
        
        // 尝试非法移动：将马移动到非法位置
        let result = make_player_move(
            game_id.clone(),
            Position { row: 9, col: 1 },
            Position { row: 5, col: 5 }
        );
        
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("非法移动"));
    }

    #[test]
    fn test_undo_move_xiangqi() {
        // 创建象棋游戏
        let game_id = start_new_game("xiangqi".to_string(), None).unwrap().game_id;
        
        // 执行一个走法
        let _ = make_player_move(
            game_id.clone(),
            Position { row: 9, col: 1 },
            Position { row: 7, col: 2 }
        );
        
        // 悔棋
        let result = undo_move(game_id.clone());
        assert!(result.is_ok());
        
        let response = result.unwrap();
        let board_state = &response.board_state;
        
        // 验证马回到原位置
        assert!(response.board_state.pieces.contains_key("9,1"));
        assert!(!response.board_state.pieces.contains_key("7,2"));
        
        // 验证轮到红方
        assert_eq!(board_state.current_player, Player::Red);
    }

    #[test]
    fn test_undo_move_no_history() {
        // 创建象棋游戏
        let game_id = start_new_game("xiangqi".to_string(), None).unwrap().game_id;
        
        // 尝试在没有历史记录时悔棋
        let result = undo_move(game_id.clone());
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("游戏状态错误"));
    }

    #[test]
    fn test_restart_game_xiangqi() {
        // 创建象棋游戏
        let game_id = start_new_game("xiangqi".to_string(), None).unwrap().game_id;
        
        // 执行一些走法
        let _ = make_player_move(
            game_id.clone(),
            Position { row: 9, col: 1 },
            Position { row: 7, col: 2 }
        );
        
        // 重新开始游戏
        let result = restart_game(game_id.clone());
        assert!(result.is_ok());
        
        let response = result.unwrap();
        let board_state = &response.board_state;
        
        // 验证棋盘恢复到初始状态
        assert!(response.board_state.pieces.contains_key("9,1"));
        assert!(!response.board_state.pieces.contains_key("7,2"));
        
        // 验证轮到红方
        assert_eq!(board_state.current_player, Player::Red);
        
        // 验证移动历史为空
        assert_eq!(board_state.move_history.len(), 0);
    }

    #[test]
    fn test_make_ai_move_xiangqi() {
        // 创建象棋游戏
        let game_id = start_new_game("xiangqi".to_string(), None).unwrap().game_id;
        
        // 先让玩家走一步（红方）
        let _ = make_player_move(
            game_id.clone(),
            Position { row: 9, col: 1 },
            Position { row: 7, col: 2 }
        );
        
        // 让 AI 走一步（黑方）
        let result = make_ai_move(game_id.clone());
        assert!(result.is_ok());
        
        let move_result = result.unwrap();
        assert!(move_result.success);
        let board_state = &move_result.new_board_state;
        
        // 验证轮到红方
        assert_eq!(board_state.current_player, Player::Red);
        
        // 验证移动历史增加了
        assert_eq!(board_state.move_history.len(), 2);
    }

    #[test]
    fn test_get_legal_moves_junqi() {
        let game_id = start_new_game("junqi".to_string(), None).unwrap().game_id;

        // 翻棋开局：未翻开的棋子没有合法走法
        let hidden_pos = GAME_SESSION_MANAGER
            .with_session(&game_id, |session| {
                match session {
                    crate::game_session::GameSession::Junqi(engine) => {
                        Ok(engine.unrevealed_positions().into_iter().next().unwrap())
                    }
                    _ => Err("wrong type".to_string()),
                }
            })
            .unwrap();

        let result = get_legal_moves(game_id.clone(), hidden_pos);
        assert!(result.is_ok());
        assert!(result.unwrap().is_empty());

        // 翻开后若是当前玩家棋子，应有走法（军旗/地雷除外）
        flip_junqi_piece(game_id.clone(), hidden_pos).unwrap();
        undo_move(game_id.clone()).unwrap();

        GAME_SESSION_MANAGER
            .with_session_mut(&game_id, |session| {
                if let crate::game_session::GameSession::Junqi(engine) = session {
                    engine.reveal_all_for_test();
                }
                Ok(())
            })
            .unwrap();

        let movable = GAME_SESSION_MANAGER
            .with_session(&game_id, |session| {
                match session {
                    crate::game_session::GameSession::Junqi(engine) => {
                        for (pos, piece) in engine.get_board_state().pieces.iter() {
                            if piece.player == Player::Red {
                                if let crate::models::PieceType::Junqi(
                                    crate::models::JunqiPiece::Flag
                                    | crate::models::JunqiPiece::Landmine,
                                ) = piece.piece_type
                                {
                                    continue;
                                }
                                let moves = engine.get_legal_moves(*pos);
                                if !moves.is_empty() {
                                    return Ok(*pos);
                                }
                            }
                        }
                        Err("no movable".to_string())
                    }
                    _ => Err("wrong type".to_string()),
                }
            })
            .unwrap();

        let moves = get_legal_moves(game_id.clone(), movable).unwrap();
        assert!(!moves.is_empty());
    }

    #[test]
    fn test_junqi_starts_with_hidden_pieces() {
        let response = start_new_game("junqi".to_string(), None).unwrap();
        for piece in response.board_state.pieces.values() {
            assert!(!piece.face_up);
        }
    }

    #[test]
    fn test_flip_junqi_piece() {
        let game_id = start_new_game("junqi".to_string(), None).unwrap().game_id;
        let pos = GAME_SESSION_MANAGER
            .with_session(&game_id, |session| {
                match session {
                    crate::game_session::GameSession::Junqi(engine) => {
                        Ok(engine.unrevealed_positions().into_iter().next().unwrap())
                    }
                    _ => Err("wrong type".to_string()),
                }
            })
            .unwrap();

        let result = flip_junqi_piece(game_id.clone(), pos).unwrap();
        assert!(result.success);
        assert!(result.new_board_state.pieces.get(&format!("{},{}", pos.row, pos.col)).unwrap().face_up);
        assert_eq!(result.new_board_state.current_player, Player::Black);
    }

    #[test]
    fn test_make_player_move_junqi() {
        let game_id = start_new_game("junqi".to_string(), None).unwrap().game_id;

        let (from, to) = GAME_SESSION_MANAGER
            .with_session_mut(&game_id, |session| {
                match session {
                    crate::game_session::GameSession::Junqi(engine) => {
                        engine.reveal_all_for_test();
                        for (pos, piece) in engine.get_board_state().pieces.iter() {
                            if piece.player == Player::Red {
                                if let crate::models::PieceType::Junqi(
                                    crate::models::JunqiPiece::Flag
                                    | crate::models::JunqiPiece::Landmine,
                                ) = piece.piece_type
                                {
                                    continue;
                                }
                                let moves = engine.get_legal_moves(*pos);
                                if !moves.is_empty() {
                                    return Ok((*pos, moves[0]));
                                }
                            }
                        }
                        Err("no move".to_string())
                    }
                    _ => Err("wrong type".to_string()),
                }
            })
            .unwrap();

        let result = make_player_move(game_id.clone(), from, to);
        assert!(result.is_ok());
        assert_eq!(result.unwrap().new_board_state.current_player, Player::Black);
    }

    #[test]
    fn test_restart_game_junqi() {
        // 创建军棋游戏
        let game_id = start_new_game("junqi".to_string(), None).unwrap().game_id;
        
        // 获取初始棋子数量
        let initial_result = GAME_SESSION_MANAGER.with_session(&game_id, |session| {
            match session {
                crate::game_session::GameSession::Junqi(engine) => {
                    Ok(engine.get_board_state().pieces.len())
                }
                _ => Err("错误的游戏类型".to_string())
            }
        });
        let initial_count = initial_result.unwrap();
        
        // 重新开始游戏
        let result = restart_game(game_id.clone());
        assert!(result.is_ok());
        
        let response = result.unwrap();
        let board_state = &response.board_state;
        
        // 验证棋子数量相同
        assert_eq!(board_state.pieces.len(), initial_count);
        
        // 验证轮到红方
        assert_eq!(board_state.current_player, Player::Red);
        
        // 验证移动历史为空
        assert_eq!(board_state.move_history.len(), 0);
    }
}
