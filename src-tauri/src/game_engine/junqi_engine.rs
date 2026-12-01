// JunqiEngine - 军棋游戏引擎
use crate::models::*;
use super::game_engine_trait::{GameEngine, GameResult, GameError};
use std::collections::HashSet;
use rand::seq::SliceRandom;
use rand::thread_rng;
use crate::models::ClientBoardState;

// 战斗结果
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BattleResult {
    AttackerWins,  // 攻击方获胜
    DefenderWins,  // 防守方获胜
    BothDie,       // 同归于尽
}

// 军棋棋盘尺寸
pub const JUNQI_ROWS: u8 = 12;
pub const JUNQI_COLS: u8 = 5;

// 营地位置（每方5个营地）
// 红方营地（底部）
pub const RED_CAMP_POSITIONS: [(u8, u8); 5] = [
    (10, 1), (10, 3),  // 第10行的两个营地
    (11, 0), (11, 2), (11, 4),  // 第11行的三个营地
];

// 黑方营地（顶部）
pub const BLACK_CAMP_POSITIONS: [(u8, u8); 5] = [
    (0, 0), (0, 2), (0, 4),  // 第0行的三个营地
    (1, 1), (1, 3),  // 第1行的两个营地
];

// 铁路线位置（军棋中铁路线连接各个位置，工兵可以沿铁路线快速移动）
// 铁路线包括所有非营地的可移动位置
lazy_static::lazy_static! {
    pub static ref RAILWAY_POSITIONS: HashSet<(u8, u8)> = {
        let mut set = HashSet::new();
        
        // 铁路线包括棋盘上除了营地和行营之外的所有位置
        // 简化实现：铁路线包括所有位置，但营地不在铁路线上
        for row in 0..JUNQI_ROWS {
            for col in 0..JUNQI_COLS {
                let pos = (row, col);
                // 检查是否是营地
                if !RED_CAMP_POSITIONS.contains(&pos) && !BLACK_CAMP_POSITIONS.contains(&pos) {
                    set.insert(pos);
                }
            }
        }
        
        set
    };
}

#[derive(Clone)]
pub struct JunqiEngine {
    board_state: BoardState,
    game_status: GameStatus,
    /// 已翻开（双方可见）的棋子位置
    revealed: HashSet<Position>,
    /// 悔棋时恢复翻开状态
    revealed_snapshots: Vec<HashSet<Position>>,
}

/// 翻棋可摆子位：兵站 + 大本营；行营开局必须空置
fn flip_placement_positions() -> Vec<Position> {
    let camps: HashSet<(u8, u8)> = RED_CAMP_POSITIONS
        .iter()
        .chain(BLACK_CAMP_POSITIONS.iter())
        .copied()
        .collect();
    let mut positions = Vec::new();
    for row in 0..JUNQI_ROWS {
        for col in 0..JUNQI_COLS {
            if !camps.contains(&(row, col)) {
                positions.push(Position::new(row, col));
            }
        }
    }
    positions
}

/// 每方 25 子（翻棋标准配置）
fn standard_side_pieces(player: Player) -> Vec<Piece> {
    vec![
        Piece::new(PieceType::Junqi(JunqiPiece::Flag), player),
        Piece::new(PieceType::Junqi(JunqiPiece::Landmine), player),
        Piece::new(PieceType::Junqi(JunqiPiece::Landmine), player),
        Piece::new(PieceType::Junqi(JunqiPiece::Landmine), player),
        Piece::new(PieceType::Junqi(JunqiPiece::Bomb), player),
        Piece::new(PieceType::Junqi(JunqiPiece::Bomb), player),
        Piece::new(PieceType::Junqi(JunqiPiece::Commander), player),
        Piece::new(PieceType::Junqi(JunqiPiece::General), player), // 军长 ×1
        Piece::new(PieceType::Junqi(JunqiPiece::Major), player),
        Piece::new(PieceType::Junqi(JunqiPiece::Major), player),
        Piece::new(PieceType::Junqi(JunqiPiece::Colonel), player),
        Piece::new(PieceType::Junqi(JunqiPiece::Colonel), player),
        Piece::new(PieceType::Junqi(JunqiPiece::Captain), player),
        Piece::new(PieceType::Junqi(JunqiPiece::Captain), player),
        Piece::new(PieceType::Junqi(JunqiPiece::Battalion), player),
        Piece::new(PieceType::Junqi(JunqiPiece::Battalion), player),
        Piece::new(PieceType::Junqi(JunqiPiece::Company), player),
        Piece::new(PieceType::Junqi(JunqiPiece::Company), player),
        Piece::new(PieceType::Junqi(JunqiPiece::Company), player),
        Piece::new(PieceType::Junqi(JunqiPiece::Platoon), player),
        Piece::new(PieceType::Junqi(JunqiPiece::Platoon), player),
        Piece::new(PieceType::Junqi(JunqiPiece::Platoon), player), // 排长 ×3
        Piece::new(PieceType::Junqi(JunqiPiece::Engineer), player),
        Piece::new(PieceType::Junqi(JunqiPiece::Engineer), player),
        Piece::new(PieceType::Junqi(JunqiPiece::Engineer), player),
    ]
}

impl GameEngine for JunqiEngine {
    fn new_game() -> Self {
        let mut board_state = BoardState::new();
        let mut rng = thread_rng();

        // 翻棋：红黑 50 子混洗，随机扣在兵站/大本营；行营空置
        let mut positions = flip_placement_positions();
        let mut pieces = standard_side_pieces(Player::Red);
        pieces.extend(standard_side_pieces(Player::Black));

        debug_assert_eq!(positions.len(), 50);
        debug_assert_eq!(pieces.len(), 50);

        positions.shuffle(&mut rng);
        pieces.shuffle(&mut rng);

        for (pos, piece) in positions.into_iter().zip(pieces) {
            board_state.pieces.insert(pos, piece);
        }

        board_state.current_player = Player::Red;

        Self {
            board_state,
            game_status: GameStatus::Ongoing,
            revealed: HashSet::new(),
            revealed_snapshots: Vec::new(),
        }
    }

    fn get_board_state(&self) -> &BoardState {
        &self.board_state
    }

    fn get_legal_moves(&self, position: Position) -> Vec<Position> {
        if !self.revealed.contains(&position) {
            return vec![];
        }

        // 获取指定位置的棋子
        let piece = match self.board_state.pieces.get(&position) {
            Some(p) => p,
            None => return vec![], // 位置上没有棋子
        };

        // 只能移动当前玩家的棋子
        if piece.player != self.board_state.current_player {
            return vec![];
        }

        // 检查棋子类型，某些棋子不能移动
        if let PieceType::Junqi(junqi_piece) = piece.piece_type {
            match junqi_piece {
                JunqiPiece::Flag | JunqiPiece::Landmine => {
                    // 军旗和地雷不能移动
                    return vec![];
                }
                _ => {}
            }
        }

        let mut legal_moves = Vec::new();

        // 根据棋子类型生成所有可能的移动
        if let PieceType::Junqi(junqi_piece) = piece.piece_type {
            match junqi_piece {
                JunqiPiece::Engineer => {
                    // 工兵在铁路线上可以沿铁路线任意移动
                    if RAILWAY_POSITIONS.contains(&(position.row, position.col)) {
                        self.get_engineer_railway_moves(position, &mut legal_moves);
                    } else {
                        // 不在铁路线上，只能移动一格
                        self.get_basic_moves(position, piece.player, &mut legal_moves);
                    }
                }
                _ => {
                    // 其他棋子只能移动一格（上下左右）
                    self.get_basic_moves(position, piece.player, &mut legal_moves);
                }
            }
        }

        legal_moves
    }

    fn make_move(&mut self, from: Position, to: Position) -> GameResult<()> {
        self.revealed_snapshots.push(self.revealed.clone());

        // 验证起始位置有棋子
        let piece = self.board_state.pieces.get(&from)
            .ok_or_else(|| GameError::InvalidInput {
                message: format!("起始位置 ({}, {}) 没有棋子", from.row, from.col)
            })?
            .clone();

        // 验证是当前玩家的棋子
        if piece.player != self.board_state.current_player {
            self.revealed_snapshots.pop();
            return Err(GameError::IllegalMove {
                from,
                to,
                reason: "不能移动对手的棋子".to_string()
            });
        }

        if !self.revealed.contains(&from) {
            self.revealed_snapshots.pop();
            return Err(GameError::IllegalMove {
                from,
                to,
                reason: "只能移动已翻开的棋子".to_string(),
            });
        }

        // 验证移动是否合法
        let legal_moves = self.get_legal_moves(from);
        if !legal_moves.contains(&to) {
            self.revealed_snapshots.pop();
            return Err(GameError::IllegalMove {
                from,
                to,
                reason: format!("该移动不在合法移动列表中")
            });
        }

        // 检查目标位置是否有棋子（战斗 / 碰暗子）
        let captured_piece = if let Some(target_piece) = self.board_state.pieces.get(&to).cloned() {
            let was_hidden = !self.revealed.contains(&to);
            self.revealed.insert(to);

            // 翻棋允许明子碰暗子：翻开后若是己方，本回合结束且不移动
            if target_piece.player == piece.player {
                if !was_hidden {
                    self.revealed_snapshots.pop();
                    return Err(GameError::IllegalMove {
                        from,
                        to,
                        reason: "不能攻击己方棋子".to_string(),
                    });
                }

                let move_record = Move {
                    from,
                    to,
                    piece: piece.clone(),
                    captured_piece: None,
                    timestamp: std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap()
                        .as_secs(),
                };
                self.board_state.move_history.push(move_record);
                self.board_state.current_player = self.board_state.current_player.opponent();
                return Ok(());
            }

            let battle_result = self.resolve_battle(&piece, &target_piece);

            match battle_result {
                BattleResult::AttackerWins => {
                    self.board_state.pieces.remove(&to);
                    self.board_state.pieces.remove(&from);
                    self.board_state.pieces.insert(to, piece);
                    self.revealed.remove(&from);
                    self.revealed.insert(to);
                    Some(target_piece)
                }
                BattleResult::DefenderWins => {
                    self.board_state.pieces.remove(&from);
                    self.revealed.remove(&from);
                    Some(piece)
                }
                BattleResult::BothDie => {
                    self.board_state.pieces.remove(&from);
                    self.board_state.pieces.remove(&to);
                    self.revealed.remove(&from);
                    self.revealed.remove(&to);
                    Some(target_piece)
                }
            }
        } else {
            self.board_state.pieces.remove(&from);
            self.board_state.pieces.insert(to, piece);
            self.revealed.remove(&from);
            self.revealed.insert(to);
            None
        };

        // 记录移动历史
        let move_record = Move {
            from,
            to,
            piece,
            captured_piece,
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
        };
        self.board_state.move_history.push(move_record);

        // 切换玩家
        self.board_state.current_player = self.board_state.current_player.opponent();

        // 更新游戏状态
        if self.is_game_over() {
            if let Some(winner) = self.get_winner() {
                self.game_status = GameStatus::Victory { winner };
            }
        }

        Ok(())
    }

    fn is_game_over(&self) -> bool {
        // 军棋游戏结束条件：一方军旗被夺取
        self.is_flag_captured(Player::Red) || self.is_flag_captured(Player::Black)
    }

    fn get_winner(&self) -> Option<Player> {
        // 如果红方军旗被夺取，黑方获胜
        if self.is_flag_captured(Player::Red) {
            return Some(Player::Black);
        }
        
        // 如果黑方军旗被夺取，红方获胜
        if self.is_flag_captured(Player::Black) {
            return Some(Player::Red);
        }
        
        // 游戏未结束
        None
    }

    fn undo_move(&mut self) -> GameResult<()> {
        // 检查是否有移动历史
        if self.board_state.move_history.is_empty() {
            return Err(GameError::InvalidState {
                message: "没有可以悔棋的移动".to_string(),
            });
        }

        if let Some(prev) = self.revealed_snapshots.pop() {
            self.revealed = prev;
        }
        
        // 获取最后一次移动
        let last_move = self.board_state.move_history.pop().unwrap();
        
        // 恢复棋子到原位置
        // 注意：在军棋中，战斗可能导致三种结果：
        // 1. 攻击方获胜：攻击方移动到目标位置，防守方被移除
        //    - 目标位置有攻击方棋子，需要移除并恢复到起始位置
        //    - captured_piece 是防守方棋子，需要恢复到目标位置
        // 2. 防守方获胜：攻击方被移除，防守方留在原位
        //    - 目标位置有防守方棋子（captured_piece），不需要移除
        //    - 攻击方棋子（last_move.piece）需要恢复到起始位置
        // 3. 同归于尽：双方都被移除
        //    - 目标位置为空
        //    - 攻击方棋子需要恢复到起始位置
        //    - 防守方棋子（captured_piece）需要恢复到目标位置
        
        // 检查目标位置是否有棋子
        let piece_at_target = self.board_state.pieces.get(&last_move.to).cloned();
        
        // 判断战斗结果并恢复状态
        if let Some(captured_piece) = last_move.captured_piece.clone() {
            // 发生了战斗
            if let Some(current_piece) = piece_at_target {
                // 目标位置有棋子
                if current_piece == last_move.piece {
                    // 攻击方获胜的情况：目标位置是攻击方棋子
                    self.board_state.pieces.remove(&last_move.to);
                    self.board_state.pieces.insert(last_move.from, last_move.piece);
                    self.board_state.pieces.insert(last_move.to, captured_piece);
                } else {
                    // 防守方获胜的情况：目标位置是防守方棋子（captured_piece）
                    // 目标位置的棋子不变，只需恢复攻击方棋子到起始位置
                    self.board_state.pieces.insert(last_move.from, last_move.piece);
                }
            } else {
                // 同归于尽的情况：目标位置为空
                self.board_state.pieces.insert(last_move.from, last_move.piece);
                self.board_state.pieces.insert(last_move.to, captured_piece);
            }
        } else {
            // 没有战斗，简单移动
            self.board_state.pieces.remove(&last_move.to);
            self.board_state.pieces.insert(last_move.from, last_move.piece);
        }
        
        // 切换回上一个玩家
        self.board_state.current_player = self.board_state.current_player.opponent();
        
        // 更新游戏状态
        if self.is_game_over() {
            if let Some(winner) = self.get_winner() {
                self.game_status = GameStatus::Victory { winner };
            }
        } else {
            self.game_status = GameStatus::Ongoing;
        }
        
        Ok(())
    }

    fn get_game_status(&self) -> GameStatus {
        self.game_status.clone()
    }
}

impl JunqiEngine {
    /// 从给定的棋盘状态创建引擎（测试用：全部棋子视为已翻开）
    pub fn from_state(board_state: BoardState) -> Self {
        let revealed = board_state.pieces.keys().copied().collect();
        Self {
            board_state,
            game_status: GameStatus::Ongoing,
            revealed,
            revealed_snapshots: Vec::new(),
        }
    }

    pub fn client_board_state(&self) -> ClientBoardState {
        ClientBoardState::from_junqi(&self.board_state, &self.revealed)
    }

    pub fn is_revealed(&self, position: Position) -> bool {
        self.revealed.contains(&position)
    }

    pub fn unrevealed_positions(&self) -> Vec<Position> {
        self.board_state
            .pieces
            .keys()
            .copied()
            .filter(|pos| !self.revealed.contains(pos))
            .collect()
    }

    /// 翻棋：翻开指定位置的暗子并结束回合
    pub fn flip_piece(&mut self, position: Position) -> GameResult<()> {
        if !self.board_state.pieces.contains_key(&position) {
            return Err(GameError::InvalidInput {
                message: format!("位置 ({}, {}) 没有棋子", position.row, position.col),
            });
        }
        if self.revealed.contains(&position) {
            return Err(GameError::IllegalMove {
                from: position,
                to: position,
                reason: "该棋子已经翻开".to_string(),
            });
        }

        self.revealed_snapshots.push(self.revealed.clone());
        self.revealed.insert(position);

        let piece = self.board_state.pieces.get(&position).cloned().unwrap();
        let move_record = Move {
            from: position,
            to: position,
            piece,
            captured_piece: None,
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
        };
        self.board_state.move_history.push(move_record);
        self.board_state.current_player = self.board_state.current_player.opponent();

        if self.is_game_over() {
            if let Some(winner) = self.get_winner() {
                self.game_status = GameStatus::Victory { winner };
            }
        }

        Ok(())
    }

    /// AI 随机选择一处可翻开的暗子
    pub fn pick_flip_position(&self) -> Option<Position> {
        let mut candidates = self.unrevealed_positions();
        if candidates.is_empty() {
            return None;
        }
        let mut rng = thread_rng();
        candidates.shuffle(&mut rng);
        candidates.first().copied()
    }

    #[cfg(test)]
    pub fn reveal_for_test(&mut self, position: Position) {
        self.revealed.insert(position);
    }

    #[cfg(test)]
    pub fn reveal_all_for_test(&mut self) {
        self.revealed = self.board_state.pieces.keys().copied().collect();
    }
    
    /// 获取棋子等级（用于战斗判定）
    /// 返回值：等级数字，0表示特殊棋子（军旗、地雷、炸弹）
    pub fn get_piece_rank(piece: &JunqiPiece) -> u8 {
        match piece {
            JunqiPiece::Commander => 9,  // 司令
            JunqiPiece::General => 8,    // 军长
            JunqiPiece::Major => 7,      // 师长
            JunqiPiece::Colonel => 6,    // 旅长
            JunqiPiece::Captain => 5,    // 团长
            JunqiPiece::Battalion => 4,  // 营长
            JunqiPiece::Company => 3,    // 连长
            JunqiPiece::Platoon => 2,    // 排长
            JunqiPiece::Engineer => 1,   // 工兵
            JunqiPiece::Flag => 0,       // 军旗
            JunqiPiece::Landmine => 0,   // 地雷
            JunqiPiece::Bomb => 0,       // 炸弹
        }
    }
    
    /// 处理战斗逻辑
    /// 根据军棋规则判定战斗结果：
    /// 1. 炸弹与任何棋子相遇都同归于尽
    /// 2. 地雷只能被工兵排除，其他棋子碰到地雷都会被炸死
    /// 3. 工兵可以排除地雷
    /// 4. 任何棋子（除工兵外）碰到军旗都获胜
    /// 5. 普通战斗：等级高的获胜，等级相同则同归于尽
    pub fn resolve_battle(&self, attacker: &Piece, defender: &Piece) -> BattleResult {
        // 提取军棋棋子类型
        let attacker_piece = match attacker.piece_type {
            PieceType::Junqi(p) => p,
            _ => panic!("攻击方不是军棋棋子"),
        };
        
        let defender_piece = match defender.piece_type {
            PieceType::Junqi(p) => p,
            _ => panic!("防守方不是军棋棋子"),
        };
        
        // 规则1：炸弹与任何棋子相遇都同归于尽
        if matches!(attacker_piece, JunqiPiece::Bomb) || matches!(defender_piece, JunqiPiece::Bomb) {
            return BattleResult::BothDie;
        }
        
        // 规则2：地雷的特殊处理
        if matches!(defender_piece, JunqiPiece::Landmine) {
            // 工兵可以排除地雷
            if matches!(attacker_piece, JunqiPiece::Engineer) {
                return BattleResult::AttackerWins;
            }
            // 其他棋子碰到地雷都会被炸死
            return BattleResult::DefenderWins;
        }
        
        // 规则3：攻击军旗
        if matches!(defender_piece, JunqiPiece::Flag) {
            // 任何棋子攻击军旗都获胜
            return BattleResult::AttackerWins;
        }
        
        // 规则4：普通战斗，比较等级
        let attacker_rank = Self::get_piece_rank(&attacker_piece);
        let defender_rank = Self::get_piece_rank(&defender_piece);
        
        if attacker_rank > defender_rank {
            BattleResult::AttackerWins
        } else if attacker_rank < defender_rank {
            BattleResult::DefenderWins
        } else {
            // 等级相同，同归于尽
            BattleResult::BothDie
        }
    }
    
    /// 获取基础移动（一格，上下左右）
    fn get_basic_moves(&self, from: Position, player: Player, legal_moves: &mut Vec<Position>) {
        // 军棋中，棋子可以向上下左右移动一格
        let directions = [(0, 1), (0, -1), (1, 0), (-1, 0)];

        for (row_delta, col_delta) in directions.iter() {
            let new_row = from.row as i8 + row_delta;
            let new_col = from.col as i8 + col_delta;

            // 检查是否在棋盘范围内
            if new_row >= 0 && new_row < JUNQI_ROWS as i8 && new_col >= 0 && new_col < JUNQI_COLS as i8 {
                let to = Position::new(new_row as u8, new_col as u8);
                
                // 检查目标位置是否可以移动（空位或敌方棋子）
                if self.can_move_to(to, player) {
                    legal_moves.push(to);
                }
            }
        }
    }

    /// 获取工兵在铁路线上的移动
    fn get_engineer_railway_moves(&self, from: Position, legal_moves: &mut Vec<Position>) {
        let piece = self.board_state.pieces.get(&from).unwrap();
        let player = piece.player;

        // 工兵在铁路线上可以沿铁路线任意移动（无棋子阻挡）
        // 使用 BFS 或 DFS 找到所有可达的铁路位置
        let mut visited = std::collections::HashSet::new();
        let mut queue = std::collections::VecDeque::new();
        
        visited.insert((from.row, from.col));
        queue.push_back(from);

        while let Some(current) = queue.pop_front() {
            // 检查四个方向
            let directions = [(0, 1), (0, -1), (1, 0), (-1, 0)];
            
            for (row_delta, col_delta) in directions.iter() {
                let new_row = current.row as i8 + row_delta;
                let new_col = current.col as i8 + col_delta;

                // 检查是否在棋盘范围内
                if new_row >= 0 && new_row < JUNQI_ROWS as i8 && new_col >= 0 && new_col < JUNQI_COLS as i8 {
                    let next_pos = (new_row as u8, new_col as u8);
                    
                    // 检查是否已访问
                    if visited.contains(&next_pos) {
                        continue;
                    }

                    // 检查是否在铁路线上
                    if !RAILWAY_POSITIONS.contains(&next_pos) {
                        continue;
                    }

                    let next_position = Position::new(next_pos.0, next_pos.1);
                    
                    // 检查该位置是否有棋子
                    if self.board_state.pieces.contains_key(&next_position) {
                        if self.can_move_to(next_position, player) {
                            legal_moves.push(next_position);
                        }
                        continue;
                    }

                    // 空位，可以移动并继续搜索
                    legal_moves.push(next_position);
                    visited.insert(next_pos);
                    queue.push_back(next_position);
                }
            }
        }
    }

    /// 空位、未翻开暗子、或已翻开的敌方棋子均可作为目标（翻棋可碰暗子）
    fn can_move_to(&self, position: Position, player: Player) -> bool {
        match self.board_state.pieces.get(&position) {
            None => true,
            Some(piece) => {
                if !self.revealed.contains(&position) {
                    true
                } else {
                    piece.player != player
                }
            }
        }
    }

    /// 检查指定玩家的军旗是否被夺取（不在棋盘上）
    pub fn is_flag_captured(&self, player: Player) -> bool {
        // 遍历棋盘上的所有棋子，查找指定玩家的军旗
        for piece in self.board_state.pieces.values() {
            if piece.player == player {
                if let PieceType::Junqi(JunqiPiece::Flag) = piece.piece_type {
                    // 找到军旗，说明未被夺取
                    return false;
                }
            }
        }
        
        // 未找到军旗，说明已被夺取
        true
    }

    /// 检查工兵是否可以在铁路线上移动到目标位置
    #[allow(dead_code)]
    pub fn can_move_on_railway(&self, from: Position, to: Position) -> bool {
        // 检查起始位置是否有工兵
        let piece = match self.board_state.pieces.get(&from) {
            Some(p) => p,
            None => return false,
        };

        // 检查是否是工兵
        if !matches!(piece.piece_type, PieceType::Junqi(JunqiPiece::Engineer)) {
            return false;
        }

        // 检查起始位置是否在铁路线上
        if !RAILWAY_POSITIONS.contains(&(from.row, from.col)) {
            return false;
        }

        // 检查目标位置是否在铁路线上
        if !RAILWAY_POSITIONS.contains(&(to.row, to.col)) {
            return false;
        }

        // 使用 BFS 检查是否可以从 from 到达 to（沿铁路线且无阻挡）
        let mut visited = std::collections::HashSet::new();
        let mut queue = std::collections::VecDeque::new();
        
        visited.insert((from.row, from.col));
        queue.push_back(from);

        while let Some(current) = queue.pop_front() {
            // 如果到达目标位置
            if current == to {
                return true;
            }

            // 检查四个方向
            let directions = [(0, 1), (0, -1), (1, 0), (-1, 0)];
            
            for (row_delta, col_delta) in directions.iter() {
                let new_row = current.row as i8 + row_delta;
                let new_col = current.col as i8 + col_delta;

                // 检查是否在棋盘范围内
                if new_row >= 0 && new_row < JUNQI_ROWS as i8 && new_col >= 0 && new_col < JUNQI_COLS as i8 {
                    let next_pos = (new_row as u8, new_col as u8);
                    
                    // 检查是否已访问
                    if visited.contains(&next_pos) {
                        continue;
                    }

                    // 检查是否在铁路线上
                    if !RAILWAY_POSITIONS.contains(&next_pos) {
                        continue;
                    }

                    let next_position = Position::new(next_pos.0, next_pos.1);
                    
                    // 如果是目标位置，检查是否可以移动到该位置
                    if next_position == to {
                        return self.can_move_to(to, piece.player);
                    }

                    // 检查该位置是否有棋子（阻挡）
                    if self.board_state.pieces.contains_key(&next_position) {
                        continue;
                    }

                    // 空位，继续搜索
                    visited.insert(next_pos);
                    queue.push_back(next_position);
                }
            }
        }

        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn find_piece_pos(game: &JunqiEngine, player: Player, kind: JunqiPiece) -> Position {
        game.get_board_state()
            .pieces
            .iter()
            .find(|(_, p)| {
                p.player == player
                    && matches!(p.piece_type, PieceType::Junqi(k) if k == kind)
            })
            .map(|(pos, _)| *pos)
            .expect("piece not found")
    }

    fn engineer_railway_board() -> JunqiEngine {
        let mut board = BoardState::new();
        board.current_player = Player::Red;
        board.pieces.insert(
            Position::new(9, 0),
            Piece::new(PieceType::Junqi(JunqiPiece::Engineer), Player::Red),
        );
        JunqiEngine::from_state(board)
    }

    fn company_move_board() -> JunqiEngine {
        let mut board = BoardState::new();
        board.current_player = Player::Red;
        board.pieces.insert(
            Position::new(7, 0),
            Piece::new(PieceType::Junqi(JunqiPiece::Company), Player::Red),
        );
        JunqiEngine::from_state(board)
    }

    #[test]
    fn test_junqi_new_game_initialization() {
        let game = JunqiEngine::new_game();
        let board_state = game.get_board_state();

        assert_eq!(board_state.pieces.len(), 50, "军棋开局应该有50个棋子");
        assert_eq!(board_state.current_player, Player::Red, "红方应该先行");
        assert!(game.revealed.is_empty(), "翻棋开局应全部背面朝上");

        // 行营开局必须空置
        for (row, col) in RED_CAMP_POSITIONS.iter().chain(BLACK_CAMP_POSITIONS.iter()) {
            assert!(
                !board_state.pieces.contains_key(&Position::new(*row, *col)),
                "行营 ({}, {}) 开局应为空",
                row,
                col
            );
        }

        let mut red_flag_count = 0;
        let mut black_flag_count = 0;
        let mut red_general = 0;
        let mut red_platoon = 0;

        for piece in board_state.pieces.values() {
            if let PieceType::Junqi(kind) = piece.piece_type {
                match (piece.player, kind) {
                    (Player::Red, JunqiPiece::Flag) => red_flag_count += 1,
                    (Player::Black, JunqiPiece::Flag) => black_flag_count += 1,
                    (Player::Red, JunqiPiece::General) => red_general += 1,
                    (Player::Red, JunqiPiece::Platoon) => red_platoon += 1,
                    _ => {}
                }
            }
        }

        assert_eq!(red_flag_count, 1, "红方应该有1个军旗");
        assert_eq!(black_flag_count, 1, "黑方应该有1个军旗");
        assert_eq!(red_general, 1, "红方军长应为1个");
        assert_eq!(red_platoon, 3, "红方排长应为3个");

        // 客户端视图：全部暗子，不泄露阵营/军衔
        let client = game.client_board_state();
        for piece in client.pieces.values() {
            assert!(!piece.face_up);
            assert!(piece.player.is_none());
            assert!(piece.piece_type.is_none());
        }
    }

    #[test]
    fn test_junqi_board_dimensions() {
        // 验证棋盘尺寸常量
        assert_eq!(JUNQI_ROWS, 12, "军棋棋盘应该有12行");
        assert_eq!(JUNQI_COLS, 5, "军棋棋盘应该有5列");
    }

    #[test]
    fn test_camp_positions() {
        // 验证营地位置数量
        assert_eq!(RED_CAMP_POSITIONS.len(), 5, "红方应该有5个营地");
        assert_eq!(BLACK_CAMP_POSITIONS.len(), 5, "黑方应该有5个营地");
        
        // 验证营地位置在棋盘范围内
        for (row, col) in RED_CAMP_POSITIONS.iter() {
            assert!(*row < JUNQI_ROWS && *col < JUNQI_COLS, "红方营地位置应该在棋盘范围内");
        }
        
        for (row, col) in BLACK_CAMP_POSITIONS.iter() {
            assert!(*row < JUNQI_ROWS && *col < JUNQI_COLS, "黑方营地位置应该在棋盘范围内");
        }
    }

    #[test]
    fn test_railway_positions() {
        // 验证铁路线位置不包含营地
        for (row, col) in RED_CAMP_POSITIONS.iter() {
            assert!(!RAILWAY_POSITIONS.contains(&(*row, *col)), "铁路线不应该包含红方营地");
        }
        
        for (row, col) in BLACK_CAMP_POSITIONS.iter() {
            assert!(!RAILWAY_POSITIONS.contains(&(*row, *col)), "铁路线不应该包含黑方营地");
        }
        
        // 验证铁路线位置数量（总位置60个，减去10个营地）
        assert_eq!(RAILWAY_POSITIONS.len(), 50, "铁路线应该有50个位置");
    }

    #[test]
    fn test_special_pieces_placement() {
        let game = JunqiEngine::new_game();
        let board_state = game.get_board_state();
        
        // 验证军旗、地雷、炸弹等特殊棋子的数量
        let mut red_landmines = 0;
        let mut black_landmines = 0;
        let mut red_bombs = 0;
        let mut black_bombs = 0;
        
        for piece in board_state.pieces.values() {
            match piece.piece_type {
                PieceType::Junqi(JunqiPiece::Landmine) => {
                    match piece.player {
                        Player::Red => red_landmines += 1,
                        Player::Black => black_landmines += 1,
                    }
                }
                PieceType::Junqi(JunqiPiece::Bomb) => {
                    match piece.player {
                        Player::Red => red_bombs += 1,
                        Player::Black => black_bombs += 1,
                    }
                }
                _ => {}
            }
        }
        
        assert_eq!(red_landmines, 3, "红方应该有3个地雷");
        assert_eq!(black_landmines, 3, "黑方应该有3个地雷");
        assert_eq!(red_bombs, 2, "红方应该有2个炸弹");
        assert_eq!(black_bombs, 2, "黑方应该有2个炸弹");
    }

    #[test]
    fn test_flag_and_landmine_cannot_move() {
        let mut game = JunqiEngine::new_game();
        game.reveal_all_for_test();

        let red_flag_pos = find_piece_pos(&game, Player::Red, JunqiPiece::Flag);
        let legal_moves = game.get_legal_moves(red_flag_pos);
        assert_eq!(legal_moves.len(), 0, "军旗不能移动");

        let red_landmine_pos = find_piece_pos(&game, Player::Red, JunqiPiece::Landmine);
        let legal_moves = game.get_legal_moves(red_landmine_pos);
        assert_eq!(legal_moves.len(), 0, "地雷不能移动");
    }

    #[test]
    fn test_basic_piece_movement() {
        let game = company_move_board();
        let company_pos = Position::new(7, 0);
        let legal_moves = game.get_legal_moves(company_pos);

        assert!(legal_moves.len() > 0, "连长应该有合法移动");

        for move_pos in legal_moves.iter() {
            let row_diff = (move_pos.row as i8 - company_pos.row as i8).abs();
            let col_diff = (move_pos.col as i8 - company_pos.col as i8).abs();
            assert_eq!(row_diff + col_diff, 1, "基础移动只能移动一格");
        }
    }

    #[test]
    fn test_engineer_basic_movement() {
        let mut game = engineer_railway_board();
        game.board_state.pieces.remove(&Position::new(8, 0));

        let engineer_pos = Position::new(9, 0);
        let legal_moves = game.get_legal_moves(engineer_pos);
        assert!(legal_moves.len() > 0, "工兵应该有合法移动");
    }

    #[test]
    fn test_engineer_railway_movement() {
        let game = engineer_railway_board();
        let engineer_pos = Position::new(9, 0);
        let legal_moves = game.get_legal_moves(engineer_pos);

        assert!(legal_moves.len() >= 1, "工兵在铁路线上应该能移动到至少一个位置");
        assert!(
            legal_moves.contains(&Position::new(8, 0))
                || legal_moves.contains(&Position::new(6, 0))
                || legal_moves.contains(&Position::new(7, 0)),
            "工兵应该能沿铁路移动"
        );
    }

    #[test]
    fn test_can_move_on_railway() {
        let game = engineer_railway_board();
        let engineer_pos = Position::new(9, 0);
        let target_pos = Position::new(6, 0);

        let can_move = game.can_move_on_railway(engineer_pos, target_pos);
        assert!(can_move, "工兵应该能沿铁路线移动到目标位置");
    }

    #[test]
    fn test_cannot_move_opponent_pieces() {
        let mut board = BoardState::new();
        board.current_player = Player::Red;
        board.pieces.insert(
            Position::new(1, 0),
            Piece::new(PieceType::Junqi(JunqiPiece::Commander), Player::Black),
        );
        let game = JunqiEngine::from_state(board);

        let legal_moves = game.get_legal_moves(Position::new(1, 0));
        assert_eq!(legal_moves.len(), 0, "不能移动对手的棋子");
    }

    #[test]
    fn test_get_piece_rank() {
        // 测试所有棋子的等级
        assert_eq!(JunqiEngine::get_piece_rank(&JunqiPiece::Commander), 9);
        assert_eq!(JunqiEngine::get_piece_rank(&JunqiPiece::General), 8);
        assert_eq!(JunqiEngine::get_piece_rank(&JunqiPiece::Major), 7);
        assert_eq!(JunqiEngine::get_piece_rank(&JunqiPiece::Colonel), 6);
        assert_eq!(JunqiEngine::get_piece_rank(&JunqiPiece::Captain), 5);
        assert_eq!(JunqiEngine::get_piece_rank(&JunqiPiece::Battalion), 4);
        assert_eq!(JunqiEngine::get_piece_rank(&JunqiPiece::Company), 3);
        assert_eq!(JunqiEngine::get_piece_rank(&JunqiPiece::Platoon), 2);
        assert_eq!(JunqiEngine::get_piece_rank(&JunqiPiece::Engineer), 1);
        assert_eq!(JunqiEngine::get_piece_rank(&JunqiPiece::Flag), 0);
        assert_eq!(JunqiEngine::get_piece_rank(&JunqiPiece::Landmine), 0);
        assert_eq!(JunqiEngine::get_piece_rank(&JunqiPiece::Bomb), 0);
    }

    #[test]
    fn test_battle_higher_rank_wins() {
        let game = JunqiEngine::new_game();
        
        // 司令（等级9）攻击军长（等级8）
        let attacker = Piece::new(PieceType::Junqi(JunqiPiece::Commander), Player::Red);
        let defender = Piece::new(PieceType::Junqi(JunqiPiece::General), Player::Black);
        
        let result = game.resolve_battle(&attacker, &defender);
        assert_eq!(result, BattleResult::AttackerWins, "等级高的应该获胜");
    }

    #[test]
    fn test_battle_lower_rank_loses() {
        let game = JunqiEngine::new_game();
        
        // 排长（等级2）攻击连长（等级3）
        let attacker = Piece::new(PieceType::Junqi(JunqiPiece::Platoon), Player::Red);
        let defender = Piece::new(PieceType::Junqi(JunqiPiece::Company), Player::Black);
        
        let result = game.resolve_battle(&attacker, &defender);
        assert_eq!(result, BattleResult::DefenderWins, "等级低的应该失败");
    }

    #[test]
    fn test_battle_same_rank_both_die() {
        let game = JunqiEngine::new_game();
        
        // 连长（等级3）攻击连长（等级3）
        let attacker = Piece::new(PieceType::Junqi(JunqiPiece::Company), Player::Red);
        let defender = Piece::new(PieceType::Junqi(JunqiPiece::Company), Player::Black);
        
        let result = game.resolve_battle(&attacker, &defender);
        assert_eq!(result, BattleResult::BothDie, "等级相同应该同归于尽");
    }

    #[test]
    fn test_bomb_kills_all() {
        let game = JunqiEngine::new_game();
        
        // 炸弹攻击司令
        let attacker = Piece::new(PieceType::Junqi(JunqiPiece::Bomb), Player::Red);
        let defender = Piece::new(PieceType::Junqi(JunqiPiece::Commander), Player::Black);
        
        let result = game.resolve_battle(&attacker, &defender);
        assert_eq!(result, BattleResult::BothDie, "炸弹应该与任何棋子同归于尽");
        
        // 司令攻击炸弹
        let attacker = Piece::new(PieceType::Junqi(JunqiPiece::Commander), Player::Red);
        let defender = Piece::new(PieceType::Junqi(JunqiPiece::Bomb), Player::Black);
        
        let result = game.resolve_battle(&attacker, &defender);
        assert_eq!(result, BattleResult::BothDie, "任何棋子碰到炸弹都同归于尽");
    }

    #[test]
    fn test_engineer_can_remove_landmine() {
        let game = JunqiEngine::new_game();
        
        // 工兵攻击地雷
        let attacker = Piece::new(PieceType::Junqi(JunqiPiece::Engineer), Player::Red);
        let defender = Piece::new(PieceType::Junqi(JunqiPiece::Landmine), Player::Black);
        
        let result = game.resolve_battle(&attacker, &defender);
        assert_eq!(result, BattleResult::AttackerWins, "工兵应该能排除地雷");
    }

    #[test]
    fn test_landmine_kills_non_engineer() {
        let game = JunqiEngine::new_game();
        
        // 司令攻击地雷
        let attacker = Piece::new(PieceType::Junqi(JunqiPiece::Commander), Player::Red);
        let defender = Piece::new(PieceType::Junqi(JunqiPiece::Landmine), Player::Black);
        
        let result = game.resolve_battle(&attacker, &defender);
        assert_eq!(result, BattleResult::DefenderWins, "非工兵碰到地雷应该被炸死");
        
        // 排长攻击地雷
        let attacker = Piece::new(PieceType::Junqi(JunqiPiece::Platoon), Player::Red);
        let defender = Piece::new(PieceType::Junqi(JunqiPiece::Landmine), Player::Black);
        
        let result = game.resolve_battle(&attacker, &defender);
        assert_eq!(result, BattleResult::DefenderWins, "非工兵碰到地雷应该被炸死");
    }

    #[test]
    fn test_capture_flag_wins() {
        let game = JunqiEngine::new_game();
        
        // 任何棋子攻击军旗都获胜
        let pieces = vec![
            JunqiPiece::Commander,
            JunqiPiece::General,
            JunqiPiece::Engineer,
            JunqiPiece::Platoon,
        ];
        
        for piece_type in pieces {
            let attacker = Piece::new(PieceType::Junqi(piece_type), Player::Red);
            let defender = Piece::new(PieceType::Junqi(JunqiPiece::Flag), Player::Black);
            
            let result = game.resolve_battle(&attacker, &defender);
            assert_eq!(result, BattleResult::AttackerWins, "攻击军旗应该获胜");
        }
    }

    #[test]
    fn test_make_move_empty_square() {
        let mut game = company_move_board();

        let from = Position::new(7, 0);
        let to = Position::new(6, 0);

        let result = game.make_move(from, to);
        assert!(result.is_ok(), "移动到空位应该成功");

        assert!(game.board_state.pieces.get(&from).is_none(), "起始位置应该为空");
        assert!(game.board_state.pieces.get(&to).is_some(), "目标位置应该有棋子");
        assert_eq!(game.board_state.current_player, Player::Black, "应该切换到黑方");
    }

    #[test]
    fn test_make_move_capture_piece() {
        let mut board = BoardState::new();
        board.current_player = Player::Red;
        board.pieces.insert(
            Position::new(6, 0),
            Piece::new(PieceType::Junqi(JunqiPiece::Commander), Player::Red),
        );
        board.pieces.insert(
            Position::new(5, 0),
            Piece::new(PieceType::Junqi(JunqiPiece::Platoon), Player::Black),
        );
        let mut game = JunqiEngine::from_state(board);

        let from = Position::new(6, 0);
        let to = Position::new(5, 0);

        let result = game.make_move(from, to);
        assert!(result.is_ok(), "战斗移动应该成功");

        assert!(game.board_state.pieces.get(&from).is_none(), "起始位置应该为空");
        let piece_at_to = game.board_state.pieces.get(&to);
        assert!(piece_at_to.is_some(), "目标位置应该有棋子");
        assert_eq!(piece_at_to.unwrap().piece_type, PieceType::Junqi(JunqiPiece::Commander), "应该是司令");
        assert_eq!(piece_at_to.unwrap().player, Player::Red, "应该是红方");
    }

    #[test]
    fn test_make_move_both_die() {
        let mut board = BoardState::new();
        board.current_player = Player::Red;
        board.pieces.insert(
            Position::new(6, 0),
            Piece::new(PieceType::Junqi(JunqiPiece::Company), Player::Red),
        );
        board.pieces.insert(
            Position::new(5, 0),
            Piece::new(PieceType::Junqi(JunqiPiece::Company), Player::Black),
        );
        let mut game = JunqiEngine::from_state(board);

        let from = Position::new(6, 0);
        let to = Position::new(5, 0);

        let result = game.make_move(from, to);
        assert!(result.is_ok(), "战斗移动应该成功");

        assert!(game.board_state.pieces.get(&from).is_none(), "起始位置应该为空");
        assert!(game.board_state.pieces.get(&to).is_none(), "目标位置应该为空（同归于尽）");
    }

    #[test]
    fn test_is_flag_captured_initial_state() {
        let game = JunqiEngine::new_game();
        
        // 初始状态下，双方军旗都应该在棋盘上
        assert!(!game.is_flag_captured(Player::Red), "红方军旗应该在棋盘上");
        assert!(!game.is_flag_captured(Player::Black), "黑方军旗应该在棋盘上");
    }

    #[test]
    fn test_is_flag_captured_after_removal() {
        let mut game = JunqiEngine::new_game();
        let red_flag_pos = find_piece_pos(&game, Player::Red, JunqiPiece::Flag);
        game.board_state.pieces.remove(&red_flag_pos);

        assert!(game.is_flag_captured(Player::Red), "红方军旗应该被夺取");
        assert!(!game.is_flag_captured(Player::Black), "黑方军旗应该还在棋盘上");
    }

    #[test]
    fn test_is_game_over_initial_state() {
        let game = JunqiEngine::new_game();
        
        // 初始状态下游戏未结束
        assert!(!game.is_game_over(), "初始状态下游戏应该未结束");
    }

    #[test]
    fn test_is_game_over_after_flag_captured() {
        let mut game = JunqiEngine::new_game();
        let red_flag_pos = find_piece_pos(&game, Player::Red, JunqiPiece::Flag);
        game.board_state.pieces.remove(&red_flag_pos);

        assert!(game.is_game_over(), "军旗被夺取后游戏应该结束");
    }

    #[test]
    fn test_get_winner_no_winner() {
        let game = JunqiEngine::new_game();
        
        // 初始状态下没有获胜方
        assert_eq!(game.get_winner(), None, "初始状态下应该没有获胜方");
    }

    #[test]
    fn test_get_winner_red_flag_captured() {
        let mut game = JunqiEngine::new_game();
        let red_flag_pos = find_piece_pos(&game, Player::Red, JunqiPiece::Flag);
        game.board_state.pieces.remove(&red_flag_pos);

        assert_eq!(game.get_winner(), Some(Player::Black), "红方军旗被夺取，黑方应该获胜");
    }

    #[test]
    fn test_get_winner_black_flag_captured() {
        let mut game = JunqiEngine::new_game();
        let black_flag_pos = find_piece_pos(&game, Player::Black, JunqiPiece::Flag);
        game.board_state.pieces.remove(&black_flag_pos);

        assert_eq!(game.get_winner(), Some(Player::Red), "黑方军旗被夺取，红方应该获胜");
    }

    #[test]
    fn test_game_ends_when_flag_captured_in_battle() {
        let mut board = BoardState::new();
        board.current_player = Player::Red;
        board.pieces.insert(
            Position::new(11, 2),
            Piece::new(PieceType::Junqi(JunqiPiece::Flag), Player::Red),
        );
        board.pieces.insert(
            Position::new(0, 0),
            Piece::new(PieceType::Junqi(JunqiPiece::Engineer), Player::Red),
        );
        board.pieces.insert(
            Position::new(0, 1),
            Piece::new(PieceType::Junqi(JunqiPiece::Flag), Player::Black),
        );
        let mut game = JunqiEngine::from_state(board);

        let from = Position::new(0, 0);
        let to = Position::new(0, 1);

        let result = game.make_move(from, to);
        assert!(result.is_ok(), "攻击军旗应该成功");

        assert!(game.is_game_over(), "夺取军旗后游戏应该结束");
        assert_eq!(game.get_winner(), Some(Player::Red), "红方应该获胜");
        assert_eq!(game.game_status, GameStatus::Victory { winner: Player::Red }, "游戏状态应该是红方获胜");
    }

    #[test]
    fn test_undo_move_simple_move() {
        let mut game = company_move_board();

        let initial_pieces_count = game.board_state.pieces.len();
        let initial_player = game.board_state.current_player;

        let from = Position::new(7, 0);
        let to = Position::new(6, 0);
        let piece_at_from = game.board_state.pieces.get(&from).unwrap().clone();

        let result = game.make_move(from, to);
        assert!(result.is_ok(), "移动应该成功");

        let undo_result = game.undo_move();
        assert!(undo_result.is_ok(), "悔棋应该成功");

        assert_eq!(game.board_state.pieces.len(), initial_pieces_count, "棋子数量应该恢复");
        assert_eq!(game.board_state.current_player, initial_player, "当前玩家应该恢复");
        assert!(game.board_state.pieces.get(&from).is_some(), "起始位置应该有棋子");
        assert_eq!(game.board_state.pieces.get(&from).unwrap(), &piece_at_from, "棋子应该恢复到原位置");
        assert!(game.board_state.pieces.get(&to).is_none(), "目标位置应该为空");
    }

    #[test]
    fn test_undo_move_with_capture() {
        let mut board = BoardState::new();
        board.current_player = Player::Red;
        board.pieces.insert(
            Position::new(6, 0),
            Piece::new(PieceType::Junqi(JunqiPiece::Commander), Player::Red),
        );
        let defender = Piece::new(PieceType::Junqi(JunqiPiece::Platoon), Player::Black);
        board.pieces.insert(Position::new(5, 0), defender.clone());
        let mut game = JunqiEngine::from_state(board);

        let initial_pieces_count = game.board_state.pieces.len();

        let from = Position::new(6, 0);
        let to = Position::new(5, 0);

        let result = game.make_move(from, to);
        assert!(result.is_ok(), "战斗移动应该成功");

        let undo_result = game.undo_move();
        assert!(undo_result.is_ok(), "悔棋应该成功");

        assert_eq!(game.board_state.pieces.len(), initial_pieces_count, "棋子数量应该恢复");
        assert_eq!(game.board_state.current_player, Player::Red, "当前玩家应该恢复为红方");

        let piece_at_from = game.board_state.pieces.get(&from);
        assert!(piece_at_from.is_some(), "起始位置应该有棋子");
        assert_eq!(piece_at_from.unwrap().piece_type, PieceType::Junqi(JunqiPiece::Commander), "应该是司令");

        let piece_at_to = game.board_state.pieces.get(&to);
        assert!(piece_at_to.is_some(), "目标位置应该有棋子");
        assert_eq!(piece_at_to.unwrap().piece_type, PieceType::Junqi(JunqiPiece::Platoon), "应该是排长");
        assert_eq!(piece_at_to.unwrap().player, Player::Black, "应该是黑方");
    }

    #[test]
    fn test_undo_move_both_die() {
        let mut board = BoardState::new();
        board.current_player = Player::Red;
        let attacker = Piece::new(PieceType::Junqi(JunqiPiece::Company), Player::Red);
        board.pieces.insert(Position::new(6, 0), attacker.clone());
        let defender = Piece::new(PieceType::Junqi(JunqiPiece::Company), Player::Black);
        board.pieces.insert(Position::new(5, 0), defender.clone());
        let mut game = JunqiEngine::from_state(board);

        let initial_pieces_count = game.board_state.pieces.len();

        let from = Position::new(6, 0);
        let to = Position::new(5, 0);

        let result = game.make_move(from, to);
        assert!(result.is_ok(), "战斗移动应该成功");

        let undo_result = game.undo_move();
        assert!(undo_result.is_ok(), "悔棋应该成功");

        assert_eq!(game.board_state.pieces.len(), initial_pieces_count, "棋子数量应该恢复");
        assert_eq!(game.board_state.current_player, Player::Red, "当前玩家应该恢复为红方");

        let piece_at_from = game.board_state.pieces.get(&from);
        assert!(piece_at_from.is_some(), "起始位置应该有棋子");
        assert_eq!(piece_at_from.unwrap().player, Player::Red, "应该是红方");

        let piece_at_to = game.board_state.pieces.get(&to);
        assert!(piece_at_to.is_some(), "目标位置应该有棋子");
        assert_eq!(piece_at_to.unwrap().player, Player::Black, "应该是黑方");
    }

    #[test]
    fn test_undo_move_empty_history() {
        let mut game = JunqiEngine::new_game();
        
        // 尝试在没有移动历史的情况下悔棋
        let result = game.undo_move();
        assert!(result.is_err(), "没有移动历史时悔棋应该失败");
        
        if let Err(GameError::InvalidState { message }) = result {
            assert!(message.contains("没有可以悔棋的移动"), "错误消息应该说明没有可悔棋的移动");
        } else {
            panic!("应该返回 InvalidState 错误");
        }
    }

    #[test]
    fn test_undo_move_multiple_times() {
        let mut board = BoardState::new();
        board.current_player = Player::Red;
        board.pieces.insert(
            Position::new(7, 0),
            Piece::new(PieceType::Junqi(JunqiPiece::Company), Player::Red),
        );
        board.pieces.insert(
            Position::new(4, 0),
            Piece::new(PieceType::Junqi(JunqiPiece::Platoon), Player::Black),
        );
        let mut game = JunqiEngine::from_state(board);

        let move1_from = Position::new(7, 0);
        let move1_to = Position::new(6, 0);
        game.make_move(move1_from, move1_to).unwrap();

        let move2_from = Position::new(4, 0);
        let move2_to = Position::new(5, 0);
        game.make_move(move2_from, move2_to).unwrap();

        game.undo_move().unwrap();
        assert_eq!(game.board_state.current_player, Player::Black, "应该是黑方回合");
        assert!(game.board_state.pieces.get(&move2_from).is_some(), "黑方棋子应该回到原位置");
        assert!(game.board_state.pieces.get(&move2_to).is_none(), "目标位置应该为空");

        game.undo_move().unwrap();
        assert_eq!(game.board_state.current_player, Player::Red, "应该是红方回合");
        assert!(game.board_state.pieces.get(&move1_from).is_some(), "红方棋子应该回到原位置");
        assert!(game.board_state.pieces.get(&move1_to).is_none(), "目标位置应该为空");
    }

    #[test]
    fn test_move_history_recorded() {
        let mut game = company_move_board();

        let from = Position::new(7, 0);
        let to = Position::new(6, 0);
        let piece = game.board_state.pieces.get(&from).unwrap().clone();

        game.make_move(from, to).unwrap();

        assert_eq!(game.board_state.move_history.len(), 1, "应该有一条移动历史");

        let last_move = &game.board_state.move_history[0];
        assert_eq!(last_move.from, from, "移动历史应该记录起始位置");
        assert_eq!(last_move.to, to, "移动历史应该记录目标位置");
        assert_eq!(last_move.piece, piece, "移动历史应该记录移动的棋子");
        assert!(last_move.captured_piece.is_none(), "移动历史应该记录没有被吃掉的棋子");
    }
}


// 属性测试已移动到 tests/ 目录
// #[cfg(test)]
// #[path = "junqi_engine_property_tests.rs"]
// mod junqi_engine_property_tests;

