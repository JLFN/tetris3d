//! Deterministic gameplay engine for the ten-level 3D Tetris campaign.
//!
//! The engine is independent of input and rendering. It owns the board, the
//! active piece, the seven-bag queue, the hold slot, scoring, level
//! progression, and the game phase state machine. Callers drive it by calling
//! the input methods and [`Game::update`] every frame with the elapsed time.

use crate::rules::{ActivePiece, BOARD_HEIGHT, Board, RotationDirection, TetrominoKind};

/// Number of campaign levels.
pub const LEVEL_COUNT: u8 = 10;

/// Time in milliseconds a grounded piece waits before locking.
pub const LOCK_DELAY_MS: f32 = 500.0;

/// Maximum number of gravity-reset moves allowed while a piece is grounded.
pub const MAX_LOCK_RESETS: u8 = 15;

/// Points awarded for each cell descended under soft drop.
pub const SOFT_DROP_POINTS_PER_CELL: u64 = 1;

/// Points awarded for each cell descended by a hard drop.
pub const HARD_DROP_POINTS_PER_CELL: u64 = 2;

/// Base line-clear scores indexed by the number of lines cleared at once.
///
/// Index 0 is unused. Index 1 through 4 hold the classic single, double,
/// triple, and tetris values; the result is multiplied by the current level.
pub const LINE_CLEAR_BASE_POINTS: [u64; 5] = [0, 100, 300, 500, 800];

/// Per-level goal, gravity interval, and soft-drop interval.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LevelSpec {
    /// One-based level number, from 1 through [`LEVEL_COUNT`].
    pub level: u8,
    /// Lines that must be cleared in this level to advance.
    pub goal_lines: u32,
    /// Automatic gravity interval in milliseconds per row.
    pub gravity_ms: u32,
    /// Soft-drop interval in milliseconds per row.
    pub soft_drop_ms: u32,
}

/// Ten campaign levels with increasing line goals and faster gravity.
const LEVEL_SPECS: [LevelSpec; LEVEL_COUNT as usize] = [
    LevelSpec {
        level: 1,
        goal_lines: 5,
        gravity_ms: 800,
        soft_drop_ms: 80,
    },
    LevelSpec {
        level: 2,
        goal_lines: 10,
        gravity_ms: 700,
        soft_drop_ms: 70,
    },
    LevelSpec {
        level: 3,
        goal_lines: 15,
        gravity_ms: 610,
        soft_drop_ms: 60,
    },
    LevelSpec {
        level: 4,
        goal_lines: 20,
        gravity_ms: 530,
        soft_drop_ms: 50,
    },
    LevelSpec {
        level: 5,
        goal_lines: 25,
        gravity_ms: 460,
        soft_drop_ms: 45,
    },
    LevelSpec {
        level: 6,
        goal_lines: 30,
        gravity_ms: 390,
        soft_drop_ms: 39,
    },
    LevelSpec {
        level: 7,
        goal_lines: 35,
        gravity_ms: 320,
        soft_drop_ms: 32,
    },
    LevelSpec {
        level: 8,
        goal_lines: 40,
        gravity_ms: 250,
        soft_drop_ms: 25,
    },
    LevelSpec {
        level: 9,
        goal_lines: 45,
        gravity_ms: 180,
        soft_drop_ms: 20,
    },
    LevelSpec {
        level: 10,
        goal_lines: 50,
        gravity_ms: 110,
        soft_drop_ms: 15,
    },
];

impl LevelSpec {
    /// Return the specification for a one-based level number.
    ///
    /// Returns `None` when `level` is zero or greater than [`LEVEL_COUNT`].
    pub fn for_level(level: u8) -> Option<Self> {
        if level == 0 || level > LEVEL_COUNT {
            return None;
        }
        LEVEL_SPECS.get(usize::from(level) - 1).copied()
    }

    /// All ten level specifications in ascending level order.
    pub fn all() -> &'static [Self] {
        &LEVEL_SPECS
    }
}

/// High-level phase of the game state machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GamePhase {
    /// Title screen before a run starts.
    Title,
    /// Level-selection screen for starting an unlocked level.
    LevelSelect,
    /// Active gameplay accepting input and gravity updates.
    Playing,
    /// Gameplay is suspended and time does not advance.
    Paused,
    /// The current level goal is complete; waiting to advance.
    LevelClear,
    /// The stack blocked a spawn or a piece locked above the board.
    GameOver,
    /// All ten levels are complete.
    Victory,
}

/// Deterministic seven-bag piece queue backed by a SplitMix64 generator.
///
/// Every sequence of seven consecutive draws contains each tetromino exactly
/// once. Two queues created with the same seed produce identical sequences.
#[derive(Debug, Clone)]
pub struct PieceQueue {
    rng: SplitMix64,
    bag: [TetrominoKind; 7],
    bag_index: usize,
}

impl PieceQueue {
    /// Create a queue whose first bag is shuffled deterministically from `seed`.
    pub fn new(seed: u64) -> Self {
        Self {
            rng: SplitMix64::new(seed),
            bag: TetrominoKind::ALL,
            bag_index: TetrominoKind::ALL.len(),
        }
    }

    /// Draw the next piece, refilling and shuffling the bag when needed.
    pub fn next_piece(&mut self) -> TetrominoKind {
        if self.bag_index >= self.bag.len() {
            self.refill();
        }
        let kind = self.bag[self.bag_index];
        self.bag_index += 1;
        kind
    }

    /// Return the next `count` pieces without consuming them.
    pub fn peek(&self, count: usize) -> Vec<TetrominoKind> {
        let mut copy = self.clone();
        let mut preview = Vec::with_capacity(count);
        for _ in 0..count {
            preview.push(copy.next_piece());
        }
        preview
    }

    fn refill(&mut self) {
        self.bag = TetrominoKind::ALL;
        let mut index = self.bag.len() - 1;
        while index > 0 {
            let swap_index = self.rng.next_bounded(index + 1);
            self.bag.swap(index, swap_index);
            index -= 1;
        }
        self.bag_index = 0;
    }
}

/// Minimal SplitMix64 generator kept private to the queue.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct SplitMix64 {
    state: u64,
}

impl SplitMix64 {
    const fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut value = self.state;
        value = (value ^ (value >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        value = (value ^ (value >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        value ^ (value >> 31)
    }

    fn next_bounded(&mut self, bound: usize) -> usize {
        (self.next_u64() % bound as u64) as usize
    }
}

/// Complete mutable state of a Tetris run.
///
/// The board size is the fixed ten-by-twenty playfield from the rules module.
/// All timers are advanced explicitly through [`Game::update`] so tests and
/// the desktop loop share identical deterministic behavior.
#[derive(Debug, Clone)]
pub struct Game {
    board: Board,
    phase: GamePhase,
    level: u8,
    run_start_level: u8,
    unlocked_level: u8,
    selected_level: u8,
    score: u64,
    lines_total: u32,
    lines_in_level: u32,
    seed: u64,
    queue: PieceQueue,
    hold: Option<TetrominoKind>,
    can_hold: bool,
    active: Option<ActivePiece>,
    grounded: bool,
    gravity_accum_ms: f32,
    lock_timer_ms: f32,
    lock_resets: u8,
    last_clear_count: u32,
}

impl Game {
    /// Create a new game in the [`GamePhase::Title`] phase.
    ///
    /// `seed` initializes the deterministic seven-bag queue and is reused on
    /// every run restart so a seed reproduces the same piece sequence.
    pub fn new(seed: u64) -> Self {
        Self {
            board: Board::new(),
            phase: GamePhase::Title,
            level: 1,
            run_start_level: 1,
            unlocked_level: 1,
            selected_level: 1,
            score: 0,
            lines_total: 0,
            lines_in_level: 0,
            seed,
            queue: PieceQueue::new(seed),
            hold: None,
            can_hold: true,
            active: None,
            grounded: false,
            gravity_accum_ms: 0.0,
            lock_timer_ms: 0.0,
            lock_resets: 0,
            last_clear_count: 0,
        }
    }

    /// Current high-level phase.
    pub const fn phase(&self) -> GamePhase {
        self.phase
    }

    /// Read-only view of the playfield.
    pub const fn board(&self) -> &Board {
        &self.board
    }

    /// Current one-based level number.
    pub const fn level(&self) -> u8 {
        self.level
    }

    /// Specification of the current level.
    pub fn level_spec(&self) -> LevelSpec {
        LevelSpec::for_level(self.level).unwrap_or(LEVEL_SPECS[0])
    }

    /// Current total score.
    pub const fn score(&self) -> u64 {
        self.score
    }

    /// Total lines cleared across the current run.
    pub const fn lines_total(&self) -> u32 {
        self.lines_total
    }

    /// Lines cleared toward the current level's goal.
    pub const fn lines_in_level(&self) -> u32 {
        self.lines_in_level
    }

    /// Number of lines required to complete the current level.
    pub fn lines_goal(&self) -> u32 {
        self.level_spec().goal_lines
    }

    /// Highest level unlocked for level selection.
    pub const fn unlocked_level(&self) -> u8 {
        self.unlocked_level
    }

    /// Level highlighted on the level-select screen.
    pub const fn selected_level(&self) -> u8 {
        self.selected_level
    }

    /// Piece currently held in the hold slot, if any.
    pub const fn held_piece(&self) -> Option<TetrominoKind> {
        self.hold
    }

    /// Whether a hold action is currently allowed.
    pub const fn can_hold(&self) -> bool {
        self.can_hold
    }

    /// Currently falling piece, or `None` outside active play.
    pub const fn active_piece(&self) -> Option<ActivePiece> {
        self.active
    }

    /// Landing position directly below the active piece.
    ///
    /// The ghost piece shares the active piece's kind, rotation, and column
    /// and rests on the lowest position that fits without colliding.
    pub fn ghost_piece(&self) -> Option<ActivePiece> {
        let mut piece = self.active?;
        loop {
            let next = piece.shifted(0, 1);
            if next.collides(&self.board) {
                return Some(piece);
            }
            piece = next;
        }
    }

    /// Upcoming pieces for previews, starting with the next piece to spawn.
    pub fn next_preview(&self) -> [TetrominoKind; 3] {
        let preview = self.queue.peek(3);
        let mut result = [TetrominoKind::I; 3];
        let mut index = 0;
        while index < 3 {
            if let Some(&kind) = preview.get(index) {
                result[index] = kind;
            }
            index += 1;
        }
        result
    }

    /// Number of lines removed by the most recent piece lock.
    pub const fn last_clear_count(&self) -> u32 {
        self.last_clear_count
    }

    /// Open the level-select screen.
    ///
    /// The highlighted level is set to the highest unlocked level. Returns
    /// `false` only when the game is already in [`GamePhase::LevelSelect`].
    pub fn open_level_select(&mut self) -> bool {
        if self.phase == GamePhase::LevelSelect {
            return false;
        }
        self.phase = GamePhase::LevelSelect;
        self.active = None;
        self.selected_level = self.unlocked_level;
        true
    }

    /// Move the level-select cursor by `delta`, clamped to the unlocked range.
    ///
    /// Returns `true` when the selected level changed.
    pub fn level_select_step(&mut self, delta: i32) -> bool {
        if self.phase != GamePhase::LevelSelect {
            return false;
        }
        let current = i32::from(self.selected_level);
        let upper = i32::from(self.unlocked_level).max(1);
        let candidate = (current + delta).clamp(1, upper);
        let candidate_level = candidate as u8;
        if candidate_level == self.selected_level {
            return false;
        }
        self.selected_level = candidate_level;
        true
    }

    /// Highlight an unlocked level on the level-select screen.
    ///
    /// Returns `false` when the phase is wrong, the level is out of range,
    /// or the level is still locked.
    pub fn select_level(&mut self, level: u8) -> bool {
        if self.phase != GamePhase::LevelSelect {
            return false;
        }
        if level == 0 || level > self.unlocked_level {
            return false;
        }
        self.selected_level = level;
        true
    }

    /// Start a fresh run at the highlighted level.
    pub fn confirm_level_select(&mut self) -> bool {
        if self.phase != GamePhase::LevelSelect {
            return false;
        }
        let level = self.selected_level.clamp(1, self.unlocked_level.max(1));
        self.start_run(level)
    }

    /// Start a fresh run at a one-based level between 1 and [`LEVEL_COUNT`].
    ///
    /// The score, line counters, board, hold slot, and queue are reset. The
    /// unlocked-level record is preserved. Returns `false` for invalid levels.
    pub fn start_run(&mut self, level: u8) -> bool {
        if level == 0 || level > LEVEL_COUNT {
            return false;
        }
        self.level = level;
        self.run_start_level = level;
        self.score = 0;
        self.lines_total = 0;
        self.lines_in_level = 0;
        self.last_clear_count = 0;
        self.board = Board::new();
        self.queue = PieceQueue::new(self.seed);
        self.hold = None;
        self.can_hold = true;
        self.active = None;
        self.grounded = false;
        self.gravity_accum_ms = 0.0;
        self.lock_timer_ms = 0.0;
        self.lock_resets = 0;
        self.phase = GamePhase::Playing;
        self.spawn_next();
        true
    }

    /// Restart a fresh run from the level at which the run started.
    ///
    /// Reset the score, lines, board, hold slot, and queue. Returns `false`
    /// outside a run phase (playing, paused, game over, or victory).
    pub fn restart(&mut self) -> bool {
        if !matches!(
            self.phase,
            GamePhase::Playing | GamePhase::Paused | GamePhase::GameOver | GamePhase::Victory
        ) {
            return false;
        }
        let start_level = self.run_start_level;
        self.start_run(start_level)
    }

    /// Toggle between [`GamePhase::Playing`] and [`GamePhase::Paused`].
    ///
    /// Returns `true` when the phase changed.
    pub fn toggle_pause(&mut self) -> bool {
        match self.phase {
            GamePhase::Playing => {
                self.phase = GamePhase::Paused;
                true
            }
            GamePhase::Paused => {
                self.phase = GamePhase::Playing;
                true
            }
            _ => false,
        }
    }

    /// Advance from a completed level to the next level.
    ///
    /// Clears the board and level progress while keeping the score, total
    /// lines, and queue state. Returns `false` outside [`GamePhase::LevelClear`].
    pub fn advance_from_level_clear(&mut self) -> bool {
        if self.phase != GamePhase::LevelClear {
            return false;
        }
        if self.level >= LEVEL_COUNT {
            self.phase = GamePhase::Victory;
            return false;
        }
        self.level += 1;
        self.lines_in_level = 0;
        self.last_clear_count = 0;
        self.board = Board::new();
        self.hold = None;
        self.can_hold = true;
        self.active = None;
        self.grounded = false;
        self.gravity_accum_ms = 0.0;
        self.lock_timer_ms = 0.0;
        self.lock_resets = 0;
        self.phase = GamePhase::Playing;
        self.spawn_next();
        true
    }

    /// Shift the active piece one column left when the destination is free.
    pub fn move_left(&mut self) -> bool {
        self.shift_active(-1)
    }

    /// Shift the active piece one column right when the destination is free.
    pub fn move_right(&mut self) -> bool {
        self.shift_active(1)
    }

    /// Rotate the active piece clockwise using SRS kicks.
    pub fn rotate_clockwise(&mut self) -> bool {
        self.rotate_active(RotationDirection::Clockwise)
    }

    /// Rotate the active piece counter-clockwise using SRS kicks.
    pub fn rotate_counter_clockwise(&mut self) -> bool {
        self.rotate_active(RotationDirection::CounterClockwise)
    }

    /// Move the active piece down one row and award soft-drop points.
    ///
    /// Returns `true` when the piece moved. When blocked, the piece becomes
    /// grounded and `false` is returned without changing the score.
    pub fn soft_drop_step(&mut self) -> bool {
        if self.phase != GamePhase::Playing {
            return false;
        }
        let Some(piece) = self.active else {
            return false;
        };
        let next = piece.shifted(0, 1);
        if next.collides(&self.board) {
            self.grounded = true;
            return false;
        }
        self.active = Some(next);
        self.grounded = false;
        self.lock_timer_ms = 0.0;
        self.score += SOFT_DROP_POINTS_PER_CELL;
        true
    }

    /// Drop the active piece straight to its ghost position, lock it, and
    /// award hard-drop points per cell.
    ///
    /// Returns the number of rows dropped. Locks the piece immediately even
    /// when the distance is zero.
    pub fn hard_drop(&mut self) -> u32 {
        if self.phase != GamePhase::Playing {
            return 0;
        }
        let Some(piece) = self.active else {
            return 0;
        };
        let Some(ghost) = self.ghost_piece() else {
            return 0;
        };
        let distance = (ghost.y - piece.y).max(0) as u32;
        self.score += u64::from(distance) * HARD_DROP_POINTS_PER_CELL;
        self.active = Some(ghost);
        self.grounded = true;
        self.lock_active_piece();
        distance
    }

    /// Swap the active piece with the hold slot, or hold the first piece.
    ///
    /// Each piece may be held once until the next piece locks. Returns `true`
    /// when the hold action executed.
    pub fn hold_piece(&mut self) -> bool {
        if self.phase != GamePhase::Playing || !self.can_hold {
            return false;
        }
        let Some(piece) = self.active.take() else {
            return false;
        };
        self.can_hold = false;
        let next_kind = if let Some(held) = self.hold.replace(piece.kind) {
            held
        } else {
            self.queue.next_piece()
        };
        self.grounded = false;
        self.gravity_accum_ms = 0.0;
        self.lock_timer_ms = 0.0;
        self.lock_resets = 0;
        self.activate_piece(ActivePiece::spawn(next_kind));
        true
    }

    /// Advance gravity and lock timers by `dt_ms` milliseconds.
    ///
    /// When `soft_drop` is true the piece falls at the level's soft-drop
    /// interval and each descended cell awards one point. While the piece is
    /// grounded, elapsed time feeds the lock-delay timer instead. Paused or
    /// finished phases ignore updates.
    pub fn update(&mut self, dt_ms: f32, soft_drop: bool) {
        if self.phase != GamePhase::Playing || dt_ms <= 0.0 {
            return;
        }
        if self.active.is_none() {
            return;
        }
        if self.grounded {
            self.lock_timer_ms += dt_ms;
            if self.lock_timer_ms >= LOCK_DELAY_MS {
                self.lock_active_piece();
            }
            return;
        }
        let spec = self.level_spec();
        let interval = if soft_drop {
            spec.soft_drop_ms as f32
        } else {
            spec.gravity_ms as f32
        };
        self.gravity_accum_ms += dt_ms;
        let max_steps = BOARD_HEIGHT.max(0) as u32 + 8;
        let mut steps = 0;
        while self.gravity_accum_ms >= interval && steps < max_steps {
            steps += 1;
            let Some(piece) = self.active else {
                return;
            };
            let next = piece.shifted(0, 1);
            if next.collides(&self.board) {
                self.grounded = true;
                self.gravity_accum_ms = 0.0;
                self.lock_timer_ms = 0.0;
                break;
            }
            self.active = Some(next);
            self.gravity_accum_ms -= interval;
            if soft_drop {
                self.score += SOFT_DROP_POINTS_PER_CELL;
            }
        }
    }

    fn shift_active(&mut self, dx: i32) -> bool {
        if self.phase != GamePhase::Playing {
            return false;
        }
        let Some(piece) = self.active else {
            return false;
        };
        let moved = piece.shifted(dx, 0);
        if moved.collides(&self.board) {
            return false;
        }
        let was_grounded = self.grounded;
        self.active = Some(moved);
        self.refresh_grounding(was_grounded);
        true
    }

    fn rotate_active(&mut self, direction: RotationDirection) -> bool {
        if self.phase != GamePhase::Playing {
            return false;
        }
        let Some(piece) = self.active else {
            return false;
        };
        let Some(rotated) = piece.try_rotate(&self.board, direction) else {
            return false;
        };
        let was_grounded = self.grounded;
        self.active = Some(rotated);
        self.refresh_grounding(was_grounded);
        true
    }

    /// Recompute whether the piece is grounded after a shift or rotation.
    ///
    /// Leaving the ground clears the lock timer. Moving while still grounded
    /// restarts the lock timer up to [`MAX_LOCK_RESETS`] times per piece.
    fn refresh_grounding(&mut self, was_grounded: bool) {
        let now_grounded = match self.active {
            Some(piece) => piece.shifted(0, 1).collides(&self.board),
            None => false,
        };
        if !now_grounded {
            self.grounded = false;
            self.lock_timer_ms = 0.0;
            return;
        }
        if was_grounded {
            if self.lock_resets < MAX_LOCK_RESETS {
                self.lock_resets += 1;
                self.lock_timer_ms = 0.0;
            }
        } else {
            self.lock_timer_ms = 0.0;
        }
        self.grounded = true;
    }

    fn spawn_next(&mut self) -> bool {
        let kind = self.queue.next_piece();
        self.activate_piece(ActivePiece::spawn(kind))
    }

    fn activate_piece(&mut self, piece: ActivePiece) -> bool {
        if piece.collides(&self.board) {
            self.active = None;
            self.phase = GamePhase::GameOver;
            return false;
        }
        self.active = Some(piece);
        self.grounded = false;
        self.gravity_accum_ms = 0.0;
        self.lock_timer_ms = 0.0;
        self.lock_resets = 0;
        true
    }

    fn lock_active_piece(&mut self) {
        let Some(piece) = self.active.take() else {
            return;
        };
        if self.board.lock_piece(&piece).is_err() {
            self.last_clear_count = 0;
            self.phase = GamePhase::GameOver;
            return;
        }
        let cleared = self.board.clear_full_lines();
        let count = cleared.len() as u32;
        self.last_clear_count = count;
        if count > 0 {
            let score_index = (count as usize).min(LINE_CLEAR_BASE_POINTS.len() - 1);
            let base = LINE_CLEAR_BASE_POINTS[score_index];
            self.score += base * u64::from(self.level);
            self.lines_total += count;
            self.lines_in_level += count;
            let goal = self.level_spec().goal_lines;
            if self.lines_in_level >= goal {
                if self.level >= LEVEL_COUNT {
                    self.unlocked_level = self.unlocked_level.max(LEVEL_COUNT);
                    self.phase = GamePhase::Victory;
                } else {
                    self.unlocked_level = self.unlocked_level.max(self.level + 1);
                    self.phase = GamePhase::LevelClear;
                }
            }
        }
        self.can_hold = true;
        self.grounded = false;
        self.gravity_accum_ms = 0.0;
        self.lock_timer_ms = 0.0;
        self.lock_resets = 0;
        if self.phase == GamePhase::Playing {
            self.spawn_next();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rules::{BOARD_WIDTH, Rotation};

    fn prepare_vertical_i_tetris(game: &mut Game) {
        game.board = Board::new();
        for y in 16..BOARD_HEIGHT {
            for x in 1..BOARD_WIDTH {
                let _ = game.board.set(x, y, Some(TetrominoKind::J));
            }
        }
        game.active = Some(ActivePiece {
            kind: TetrominoKind::I,
            rotation: Rotation::Right,
            x: -2,
            y: 16,
        });
        game.phase = GamePhase::Playing;
        game.grounded = false;
        game.gravity_accum_ms = 0.0;
        game.lock_timer_ms = 0.0;
        game.lock_resets = 0;
    }

    fn prepare_vertical_i_clear(game: &mut Game, lines: usize) {
        game.board = Board::new();
        let start = BOARD_HEIGHT - lines as i32;
        for y in start..BOARD_HEIGHT {
            for x in 1..BOARD_WIDTH {
                let _ = game.board.set(x, y, Some(TetrominoKind::J));
            }
        }
        game.active = Some(ActivePiece {
            kind: TetrominoKind::I,
            rotation: Rotation::Right,
            x: -2,
            y: 16,
        });
        game.phase = GamePhase::Playing;
        game.grounded = false;
        game.gravity_accum_ms = 0.0;
        game.lock_timer_ms = 0.0;
        game.lock_resets = 0;
    }

    fn drop_to_ground(game: &mut Game) {
        let mut guard = 0;
        while game.soft_drop_step() {
            guard += 1;
            assert!(guard < 64, "piece failed to reach the ground");
        }
    }

    #[test]
    fn level_specs_define_ten_progressive_levels() {
        assert_eq!(LEVEL_COUNT, 10);
        assert!(LevelSpec::for_level(0).is_none());
        assert!(LevelSpec::for_level(11).is_none());
        let all = LevelSpec::all();
        assert_eq!(all.len(), 10);
        let mut previous_gravity = u32::MAX;
        let mut previous_soft = u32::MAX;
        let mut previous_goal = 0;
        for (index, spec) in all.iter().enumerate() {
            let expected_level = (index + 1) as u8;
            assert_eq!(spec.level, expected_level);
            assert_eq!(LevelSpec::for_level(spec.level), Some(*spec));
            assert!(spec.goal_lines > previous_goal, "goal must increase");
            assert!(spec.gravity_ms < previous_gravity, "gravity must speed up");
            assert!(spec.soft_drop_ms < previous_soft, "soft drop must speed up");
            assert!(
                spec.soft_drop_ms < spec.gravity_ms,
                "soft drop must beat gravity"
            );
            previous_goal = spec.goal_lines;
            previous_gravity = spec.gravity_ms;
            previous_soft = spec.soft_drop_ms;
        }
        assert_eq!(all[0].goal_lines, 5);
        assert_eq!(all[9].goal_lines, 50);
    }

    #[test]
    fn piece_queue_bags_are_deterministic_and_complete() {
        let mut first = PieceQueue::new(1234);
        let mut second = PieceQueue::new(1234);
        let first_sequence: Vec<TetrominoKind> = (0..14).map(|_| first.next_piece()).collect();
        let second_sequence: Vec<TetrominoKind> = (0..14).map(|_| second.next_piece()).collect();
        assert_eq!(first_sequence, second_sequence);
        for chunk in first_sequence.chunks(7) {
            let mut kinds = chunk.to_vec();
            kinds.sort_unstable_by_key(|kind| kind.index());
            assert_eq!(kinds, TetrominoKind::ALL.to_vec());
        }
        let preview_queue = PieceQueue::new(1234);
        let preview = preview_queue.peek(14);
        assert_eq!(preview, first_sequence);
        let mut different = PieceQueue::new(4321);
        let other: Vec<TetrominoKind> = (0..14).map(|_| different.next_piece()).collect();
        assert_ne!(first_sequence, other);
    }

    #[test]
    fn start_run_resets_state_and_spawns_first_queue_piece() {
        let mut game = Game::new(77);
        assert_eq!(game.phase(), GamePhase::Title);
        assert!(game.start_run(1));
        assert_eq!(game.phase(), GamePhase::Playing);
        assert_eq!(game.level(), 1);
        assert_eq!(game.score(), 0);
        assert_eq!(game.lines_total(), 0);
        assert_eq!(game.lines_in_level(), 0);
        assert_eq!(game.unlocked_level(), 1);
        assert!(game.board().cells().iter().all(Option::is_none));
        let Some(active) = game.active_piece() else {
            panic!("run must spawn an active piece");
        };
        let mut reference = PieceQueue::new(77);
        assert_eq!(active.kind, reference.next_piece());
        assert_eq!(game.next_preview().to_vec(), reference.peek(3));
        assert!(game.can_hold());
        assert!(game.held_piece().is_none());
        assert!(!game.start_run(0));
        assert!(!game.start_run(11));
        assert_eq!(game.phase(), GamePhase::Playing);
    }

    #[test]
    fn ghost_anchor_rests_on_lowest_free_row() {
        let mut game = Game::new(9);
        assert!(game.start_run(1));
        let Some(active) = game.active_piece() else {
            panic!("piece expected");
        };
        let Some(ghost) = game.ghost_piece() else {
            panic!("ghost expected");
        };
        assert_eq!(ghost.kind, active.kind);
        assert_eq!(ghost.rotation, active.rotation);
        assert_eq!(ghost.x, active.x);
        assert!(ghost.y >= active.y);
        assert!(!ghost.collides(game.board()));
        assert!(ghost.shifted(0, 1).collides(game.board()));
    }

    #[test]
    fn gravity_moves_on_interval_and_soft_drop_scores_per_cell() {
        let mut game = Game::new(3);
        assert!(game.start_run(1));
        let spec = game.level_spec();
        let Some(start) = game.active_piece() else {
            panic!("piece expected");
        };
        let gravity = spec.gravity_ms as f32;
        game.update(gravity - 1.0, false);
        let Some(held_y) = game.active_piece().map(|piece| piece.y) else {
            panic!("piece expected");
        };
        assert_eq!(held_y, start.y);
        assert_eq!(game.score(), 0);
        game.update(1.0, false);
        let Some(after_gravity) = game.active_piece() else {
            panic!("piece expected");
        };
        assert_eq!(after_gravity.y, start.y + 1);
        assert_eq!(game.score(), 0);

        let soft = spec.soft_drop_ms as f32;
        game.update(soft, true);
        let Some(after_soft) = game.active_piece() else {
            panic!("piece expected");
        };
        assert_eq!(after_soft.y, after_gravity.y + 1);
        assert_eq!(game.score(), SOFT_DROP_POINTS_PER_CELL);
    }

    #[test]
    fn soft_drop_step_scores_one_per_cell_and_stops_when_grounded() {
        let mut game = Game::new(4);
        assert!(game.start_run(1));
        let Some(start) = game.active_piece() else {
            panic!("piece expected");
        };
        let Some(ghost) = game.ghost_piece() else {
            panic!("ghost expected");
        };
        let expected_cells = (ghost.y - start.y) as u64;
        let mut moves = 0u64;
        while game.soft_drop_step() {
            moves += 1;
            assert!(moves < 64);
        }
        assert_eq!(moves, expected_cells);
        assert_eq!(game.score(), expected_cells * SOFT_DROP_POINTS_PER_CELL);
        let Some(grounded_ghost) = game.ghost_piece() else {
            panic!("ghost expected");
        };
        assert_eq!(grounded_ghost.y, ghost.y);
        assert!(!game.soft_drop_step());
        assert_eq!(game.score(), expected_cells * SOFT_DROP_POINTS_PER_CELL);
    }

    #[test]
    fn hard_drop_scores_two_per_cell_and_locks_piece() {
        let mut game = Game::new(5);
        assert!(game.start_run(1));
        let Some(start) = game.active_piece() else {
            panic!("piece expected");
        };
        let Some(ghost) = game.ghost_piece() else {
            panic!("ghost expected");
        };
        let expected_distance = (ghost.y - start.y) as u32;
        let Some(first_kind) = game.queue.peek(1).first().copied() else {
            panic!("queue preview expected");
        };
        let dropped = game.hard_drop();
        assert_eq!(dropped, expected_distance);
        assert_eq!(
            game.score(),
            u64::from(expected_distance) * HARD_DROP_POINTS_PER_CELL
        );
        let locked_cells = ghost.cells();
        for (x, y) in locked_cells {
            assert_eq!(game.board().cell(x, y), Some(start.kind));
        }
        let Some(next_active) = game.active_piece() else {
            panic!("next piece expected");
        };
        assert_eq!(next_active.kind, first_kind);
        assert_eq!(game.phase(), GamePhase::Playing);
        assert!(game.can_hold());
    }

    #[test]
    fn lock_delay_locks_after_grounding_and_movement_resets_timer() {
        let mut game = Game::new(6);
        assert!(game.start_run(1));
        drop_to_ground(&mut game);
        let Some(grounded) = game.active_piece() else {
            panic!("piece expected");
        };
        game.update(LOCK_DELAY_MS - 1.0, false);
        let Some(still) = game.active_piece() else {
            panic!("piece should still be active");
        };
        assert_eq!(still, grounded);
        assert!(game.move_right());
        game.update(LOCK_DELAY_MS - 1.0, false);
        let Some(shifted) = game.active_piece() else {
            panic!("reset timer should prevent lock");
        };
        assert_eq!(shifted.x, grounded.x + 1);
        game.update(1.0, false);
        let Some(new_active) = game.active_piece() else {
            panic!("next piece expected after lock");
        };
        assert_ne!(new_active, shifted);
        let occupied = game
            .board()
            .cells()
            .iter()
            .filter(|cell| cell.is_some())
            .count();
        assert_eq!(occupied, 4);
    }

    #[test]
    fn lock_delay_resets_are_limited_to_fifteen_moves() {
        let mut game = Game::new(7);
        assert!(game.start_run(1));
        drop_to_ground(&mut game);
        let Some(grounded) = game.active_piece() else {
            panic!("piece expected");
        };
        game.update(200.0, false);
        for step in 0..MAX_LOCK_RESETS {
            let moved = if step % 2 == 0 {
                game.move_right()
            } else {
                game.move_left()
            };
            assert!(moved, "reset move {step} should succeed");
        }
        game.update(300.0, false);
        let Some(still) = game.active_piece() else {
            panic!("timer should be 300");
        };
        assert_ne!(still, grounded);
        let extra = if MAX_LOCK_RESETS.is_multiple_of(2) {
            game.move_left()
        } else {
            game.move_right()
        };
        assert!(extra, "extra move should still translate the piece");
        game.update(200.0, false);
        let Some(next) = game.active_piece() else {
            panic!("next piece expected after forced lock");
        };
        assert_ne!(next, still);
        let occupied = game
            .board()
            .cells()
            .iter()
            .filter(|cell| cell.is_some())
            .count();
        assert_eq!(occupied, 4);
    }

    #[test]
    fn gravity_landing_locks_into_board() {
        let mut game = Game::new(8);
        assert!(game.start_run(1));
        let Some(start) = game.active_piece() else {
            panic!("piece expected");
        };
        let Some(ghost) = game.ghost_piece() else {
            panic!("ghost expected");
        };
        let gravity = game.level_spec().gravity_ms;
        let mut guard = 0;
        while !game.grounded {
            game.update(gravity as f32, false);
            guard += 1;
            assert!(guard < 40, "piece failed to land under gravity");
        }
        let Some(landed) = game.active_piece() else {
            panic!("piece expected");
        };
        assert_eq!(landed.y, ghost.y);
        let expected_next = game.next_preview()[0];
        game.update(LOCK_DELAY_MS, false);
        let Some(next) = game.active_piece() else {
            panic!("next piece expected");
        };
        assert_eq!(next, ActivePiece::spawn(expected_next));
        for (x, y) in ghost.cells() {
            assert_eq!(game.board().cell(x, y), Some(start.kind));
        }
    }

    #[test]
    fn hold_swaps_pieces_once_per_lock() {
        let mut game = Game::new(10);
        assert!(game.start_run(1));
        let Some(first) = game.active_piece() else {
            panic!("first piece expected");
        };
        let preview = game.next_preview();
        assert!(game.hold_piece());
        assert_eq!(game.held_piece(), Some(first.kind));
        assert!(!game.can_hold());
        let Some(second) = game.active_piece() else {
            panic!("second piece expected");
        };
        assert_eq!(second.kind, preview[0]);
        assert_eq!(second.rotation, Rotation::Spawn);
        assert!(!game.hold_piece());
        game.hard_drop();
        assert!(game.can_hold());
        let Some(third) = game.active_piece() else {
            panic!("third piece expected");
        };
        assert!(game.hold_piece());
        let Some(swapped) = game.active_piece() else {
            panic!("held piece should spawn");
        };
        assert_eq!(swapped.kind, first.kind);
        assert_eq!(game.held_piece(), Some(third.kind));
        assert!(!game.can_hold());
    }

    #[test]
    fn line_clear_scoring_covers_single_double_triple_and_tetris() {
        let cases = [(1usize, 100u64), (2, 300), (3, 500), (4, 800)];
        for (lines, base) in cases {
            let mut game = Game::new(12);
            assert!(game.start_run(1));
            prepare_vertical_i_clear(&mut game, lines);
            let dropped = game.hard_drop();
            assert_eq!(dropped, 0);
            assert_eq!(game.score(), base);
            assert_eq!(game.lines_total(), lines as u32);
            assert_eq!(game.lines_in_level(), lines as u32);
            assert_eq!(game.last_clear_count(), lines as u32);
            let remaining = game
                .board()
                .cells()
                .iter()
                .filter(|cell| cell.is_some())
                .count();
            assert_eq!(remaining, 4 - lines);
        }
    }

    #[test]
    fn line_clear_scores_scale_with_all_ten_levels() {
        for level in 1..=LEVEL_COUNT {
            let mut game = Game::new(13);
            assert!(game.start_run(level));
            prepare_vertical_i_clear(&mut game, 1);
            game.hard_drop();
            assert_eq!(game.score(), 100 * u64::from(level));
        }
    }

    #[test]
    fn ten_level_progression_reaches_level_clear_and_victory() {
        let mut game = Game::new(14);
        assert!(game.start_run(1));
        let mut expected_score = 0u64;
        for current_level in 1..=9 {
            assert_eq!(game.level(), current_level);
            while game.phase() == GamePhase::Playing {
                prepare_vertical_i_tetris(&mut game);
                assert_eq!(game.hard_drop(), 0);
            }
            assert_eq!(game.phase(), GamePhase::LevelClear);
            assert_eq!(game.unlocked_level(), current_level + 1);
            let Some(spec) = LevelSpec::for_level(current_level) else {
                panic!("missing level spec");
            };
            let clears = u64::from(spec.goal_lines).div_ceil(4);
            expected_score += 800 * u64::from(current_level) * clears;
            assert_eq!(game.score(), expected_score);
            assert!(game.advance_from_level_clear());
            assert_eq!(game.phase(), GamePhase::Playing);
            assert_eq!(game.level(), current_level + 1);
            assert_eq!(game.lines_in_level(), 0);
            assert!(game.board().cells().iter().all(Option::is_none));
            assert!(game.active_piece().is_some());
        }
        while game.phase() == GamePhase::Playing {
            prepare_vertical_i_tetris(&mut game);
            assert_eq!(game.hard_drop(), 0);
        }
        assert_eq!(game.phase(), GamePhase::Victory);
        assert_eq!(game.unlocked_level(), LEVEL_COUNT);
        let Some(last_spec) = LevelSpec::for_level(LEVEL_COUNT) else {
            panic!("missing level ten spec");
        };
        let last_clears = u64::from(last_spec.goal_lines).div_ceil(4);
        expected_score += 800 * u64::from(LEVEL_COUNT) * last_clears;
        assert_eq!(game.score(), expected_score);
        assert!(!game.advance_from_level_clear());
        assert_eq!(game.phase(), GamePhase::Victory);
    }

    #[test]
    fn game_over_on_spawn_collision() {
        let mut game = Game::new(15);
        assert!(game.start_run(1));
        game.board = Board::new();
        for x in 0..BOARD_WIDTH - 1 {
            let _ = game.board.set(x, 0, Some(TetrominoKind::T));
            let _ = game.board.set(x, 1, Some(TetrominoKind::T));
        }
        game.active = Some(ActivePiece {
            kind: TetrominoKind::O,
            rotation: Rotation::Spawn,
            x: 0,
            y: 18,
        });
        game.grounded = false;
        game.hard_drop();
        assert_eq!(game.phase(), GamePhase::GameOver);
        assert!(game.active_piece().is_none());
    }

    #[test]
    fn game_over_on_lock_out_above_visible_board() {
        let mut game = Game::new(16);
        assert!(game.start_run(1));
        game.board = Board::new();
        for x in 0..BOARD_WIDTH {
            let _ = game.board.set(x, 0, Some(TetrominoKind::T));
        }
        game.active = Some(ActivePiece {
            kind: TetrominoKind::O,
            rotation: Rotation::Spawn,
            x: 4,
            y: -3,
        });
        game.grounded = false;
        let Some(active) = game.active_piece() else {
            panic!("piece expected");
        };
        assert!(!active.collides(game.board()));
        let dropped = game.hard_drop();
        assert_eq!(dropped, 1);
        assert_eq!(game.phase(), GamePhase::GameOver);
        assert!(game.active_piece().is_none());
    }

    #[test]
    fn game_over_on_mixed_above_and_visible_lock() {
        let mut game = Game::new(17);
        assert!(game.start_run(1));
        game.board = Board::new();
        game.active = Some(ActivePiece {
            kind: TetrominoKind::O,
            rotation: Rotation::Spawn,
            x: 4,
            y: -1,
        });
        game.grounded = false;
        let Some(piece) = game.active_piece() else {
            panic!("piece expected");
        };
        assert!(piece.cells().iter().any(|(_, y)| *y < 0));
        assert!(piece.cells().iter().any(|(_, y)| *y >= 0));

        game.lock_active_piece();
        assert_eq!(game.phase(), GamePhase::GameOver);
        assert!(game.active_piece().is_none());
        assert!(game.board.cells().iter().all(Option::is_none));
    }

    #[test]
    fn pause_freezes_updates_and_toggle_returns_to_play() {
        let mut game = Game::new(17);
        assert!(game.start_run(1));
        let Some(start) = game.active_piece() else {
            panic!("piece expected");
        };
        assert!(game.toggle_pause());
        assert_eq!(game.phase(), GamePhase::Paused);
        game.update(10_000.0, true);
        let Some(paused_piece) = game.active_piece() else {
            panic!("piece expected");
        };
        assert_eq!(paused_piece, start);
        assert_eq!(game.score(), 0);
        assert!(!game.move_left());
        assert_eq!(game.hard_drop(), 0);
        assert!(game.toggle_pause());
        assert_eq!(game.phase(), GamePhase::Playing);
        game.update(game.level_spec().gravity_ms as f32, false);
        let Some(moved) = game.active_piece() else {
            panic!("piece expected");
        };
        assert_eq!(moved.y, start.y + 1);
    }

    #[test]
    fn restart_resets_run_to_starting_level() {
        let mut game = Game::new(18);
        assert!(game.start_run(3));
        game.hard_drop();
        assert!(game.toggle_pause());
        assert_eq!(game.phase(), GamePhase::Paused);
        assert!(game.restart());
        assert_eq!(game.phase(), GamePhase::Playing);
        assert_eq!(game.level(), 3);
        assert_eq!(game.score(), 0);
        assert_eq!(game.lines_total(), 0);
        assert_eq!(game.lines_in_level(), 0);
        assert!(game.board().cells().iter().all(Option::is_none));
        let Some(active) = game.active_piece() else {
            panic!("piece expected after restart");
        };
        let mut reference = PieceQueue::new(18);
        assert_eq!(active, ActivePiece::spawn(reference.next_piece()));
    }

    #[test]
    fn level_select_tracks_unlock_and_starts_selected_level() {
        let mut game = Game::new(19);
        assert_eq!(game.phase(), GamePhase::Title);
        assert!(game.open_level_select());
        assert_eq!(game.phase(), GamePhase::LevelSelect);
        assert_eq!(game.selected_level(), 1);
        assert!(!game.level_select_step(1));
        assert!(!game.select_level(2));
        assert!(game.select_level(1));
        assert!(game.confirm_level_select());
        assert_eq!(game.phase(), GamePhase::Playing);
        assert_eq!(game.level(), 1);

        while game.phase() == GamePhase::Playing {
            prepare_vertical_i_tetris(&mut game);
            game.hard_drop();
        }
        assert_eq!(game.phase(), GamePhase::LevelClear);
        assert_eq!(game.unlocked_level(), 2);
        assert!(game.advance_from_level_clear());
        assert_eq!(game.level(), 2);
        assert!(game.open_level_select());
        assert_eq!(game.phase(), GamePhase::LevelSelect);
        assert_eq!(game.selected_level(), 2);
        assert!(game.level_select_step(-5));
        assert_eq!(game.selected_level(), 1);
        assert!(game.level_select_step(5));
        assert_eq!(game.selected_level(), 2);
        assert!(game.select_level(2));
        assert!(game.confirm_level_select());
        assert_eq!(game.phase(), GamePhase::Playing);
        assert_eq!(game.level(), 2);
        assert_eq!(game.score(), 0);
        assert_eq!(game.lines_total(), 0);
        assert_eq!(game.lines_in_level(), 0);
        assert!(!game.select_level(3));
    }

    #[test]
    fn movement_respects_walls_and_rotation_changes_orientation() {
        let mut game = Game::new(20);
        assert!(game.start_run(1));
        game.active = Some(ActivePiece {
            kind: TetrominoKind::O,
            rotation: Rotation::Spawn,
            x: 0,
            y: 5,
        });
        game.grounded = false;
        assert!(!game.move_left());
        assert!(game.move_right());
        let Some(piece) = game.active_piece() else {
            panic!("piece expected");
        };
        assert_eq!(piece.x, 1);
        assert!(game.rotate_clockwise());
        let Some(rotated) = game.active_piece() else {
            panic!("piece expected");
        };
        assert_eq!(rotated.rotation, Rotation::Right);
        assert_eq!(rotated.kind, TetrominoKind::O);
    }
}
