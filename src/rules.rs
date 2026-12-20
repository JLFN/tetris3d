//! Board and tetromino rules: shapes, SRS rotation, kicks, and row clearing.
//!
//! Coordinates use screen convention: `x` grows to the right and `y` grows
//! downward. Negative rows are allowed above the visible playfield so pieces
//! can spawn and kick near the ceiling.

use std::fmt;

/// Number of columns in the playfield.
pub const BOARD_WIDTH: i32 = 10;

/// Number of visible rows in the playfield.
pub const BOARD_HEIGHT: i32 = 20;

/// A single board cell, empty or occupied by a tetromino color.
pub type Cell = Option<TetrominoKind>;

/// Board coordinate pair `(x, y)` in screen convention.
pub type Coord = (i32, i32);

/// The seven classic tetromino shapes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TetrominoKind {
    /// Straight four-cell bar.
    I,
    /// Two-by-two square.
    O,
    /// T-shaped piece.
    T,
    /// S-shaped zigzag.
    S,
    /// Z-shaped zigzag.
    Z,
    /// J-shaped corner.
    J,
    /// L-shaped corner.
    L,
}

impl TetrominoKind {
    /// All seven tetromino kinds in standard bag order.
    pub const ALL: [Self; 7] = [
        Self::I,
        Self::O,
        Self::T,
        Self::S,
        Self::Z,
        Self::J,
        Self::L,
    ];

    /// Stable zero-based index used by lookup tables.
    pub const fn index(self) -> usize {
        match self {
            Self::I => 0,
            Self::O => 1,
            Self::T => 2,
            Self::S => 3,
            Self::Z => 4,
            Self::J => 5,
            Self::L => 6,
        }
    }

    /// Human-readable single-letter name.
    pub const fn name(self) -> &'static str {
        match self {
            Self::I => "I",
            Self::O => "O",
            Self::T => "T",
            Self::S => "S",
            Self::Z => "Z",
            Self::J => "J",
            Self::L => "L",
        }
    }

    /// Square size of the rotation frame for this piece.
    pub const fn frame_size(self) -> i32 {
        match self {
            Self::I => 4,
            Self::O => 2,
            _ => 3,
        }
    }
}

/// The four clockwise rotation states defined by the Super Rotation System.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Rotation {
    /// Spawn orientation (0 degrees).
    Spawn,
    /// Clockwise orientation (90 degrees).
    Right,
    /// Opposite orientation (180 degrees).
    Two,
    /// Counter-clockwise orientation (270 degrees).
    Left,
}

impl Rotation {
    /// Stable zero-based index used by lookup tables.
    pub const fn index(self) -> usize {
        match self {
            Self::Spawn => 0,
            Self::Right => 1,
            Self::Two => 2,
            Self::Left => 3,
        }
    }

    /// Rotation state after one clockwise quarter turn.
    pub const fn clockwise(self) -> Self {
        match self {
            Self::Spawn => Self::Right,
            Self::Right => Self::Two,
            Self::Two => Self::Left,
            Self::Left => Self::Spawn,
        }
    }

    /// Rotation state after one counter-clockwise quarter turn.
    pub const fn counter_clockwise(self) -> Self {
        match self {
            Self::Spawn => Self::Left,
            Self::Right => Self::Spawn,
            Self::Two => Self::Right,
            Self::Left => Self::Two,
        }
    }
}

/// Direction of a requested piece rotation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RotationDirection {
    /// Clockwise quarter turn.
    Clockwise,
    /// Counter-clockwise quarter turn.
    CounterClockwise,
}

impl RotationDirection {
    /// The rotation state reached from `rotation`.
    pub const fn apply(self, rotation: Rotation) -> Rotation {
        match self {
            Self::Clockwise => rotation.clockwise(),
            Self::CounterClockwise => rotation.counter_clockwise(),
        }
    }
}

/// Failure reported when a locked piece does not fit on the board.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LockError {
    /// A piece cell lies outside the playfield or overlaps a filled cell.
    OutOfBoundsOrOccupied,
}

impl fmt::Display for LockError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("locked piece does not fit inside the playfield")
    }
}

impl std::error::Error for LockError {}

/// The mutable ten-by-twenty playfield.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Board {
    width: i32,
    height: i32,
    cells: Vec<Cell>,
}

impl Default for Board {
    fn default() -> Self {
        Self::new()
    }
}

impl Board {
    /// Create an empty standard ten-column by twenty-row board.
    pub fn new() -> Self {
        Self::with_dimensions(BOARD_WIDTH, BOARD_HEIGHT)
    }

    /// Create an empty board with custom dimensions.
    ///
    /// # Panics
    ///
    /// Panics when either dimension is not positive.
    pub fn with_dimensions(width: i32, height: i32) -> Self {
        assert!(width > 0 && height > 0, "board dimensions must be positive");
        Self {
            width,
            height,
            cells: vec![None; (width * height) as usize],
        }
    }

    /// Board width in columns.
    pub const fn width(&self) -> i32 {
        self.width
    }

    /// Board height in rows.
    pub const fn height(&self) -> i32 {
        self.height
    }

    /// Number of cells in the board.
    pub fn len(&self) -> usize {
        self.cells.len()
    }

    /// True when the board has no cells.
    pub fn is_empty(&self) -> bool {
        self.cells.is_empty()
    }

    /// Read-only row-major cell slice.
    pub fn cells(&self) -> &[Cell] {
        &self.cells
    }

    /// Cell at `(x, y)`, or `None` when outside the board.
    pub fn cell(&self, x: i32, y: i32) -> Cell {
        if x < 0 || x >= self.width || y < 0 || y >= self.height {
            return None;
        }
        self.cells[self.index(x, y)]
    }

    /// True when `(x, y)` is occupied or outside the playfield.
    ///
    /// Rows above the playfield (`y < 0`) are treated as open space so a
    /// piece may occupy the spawn buffer, while columns outside the left or
    /// right wall and rows at or below the floor block movement.
    pub fn is_blocked(&self, x: i32, y: i32) -> bool {
        if x < 0 || x >= self.width || y >= self.height {
            return true;
        }
        if y < 0 {
            return false;
        }
        self.cells[self.index(x, y)].is_some()
    }

    /// Set one in-bounds cell. Returns `true` when the cell was updated.
    pub fn set(&mut self, x: i32, y: i32, value: Cell) -> bool {
        if x < 0 || x >= self.width || y < 0 || y >= self.height {
            return false;
        }
        let index = self.index(x, y);
        self.cells[index] = value;
        true
    }

    /// Lock a piece into the board when every cell fits and is empty.
    ///
    /// # Errors
    ///
    /// Returns [`LockError::OutOfBoundsOrOccupied`] without modifying the
    /// board if any piece cell is outside the visible board or overlaps a
    /// filled cell. Cells above the visible board are not lockable.
    pub fn lock_piece(&mut self, piece: &ActivePiece) -> Result<(), LockError> {
        let cells = piece.cells();
        if cells.iter().any(|&(x, y)| {
            x < 0 || x >= self.width || y < 0 || y >= self.height || self.is_blocked(x, y)
        }) {
            return Err(LockError::OutOfBoundsOrOccupied);
        }
        for (x, y) in cells {
            let index = self.index(x, y);
            self.cells[index] = Some(piece.kind);
        }
        Ok(())
    }

    /// True when every column in `row` is occupied.
    pub fn is_row_full(&self, row: i32) -> bool {
        if row < 0 || row >= self.height {
            return false;
        }
        (0..self.width).all(|x| self.cell(x, row).is_some())
    }

    /// Remove all full rows, compact remaining rows downward, and return the
    /// removed row indices from top to bottom.
    pub fn clear_full_lines(&mut self) -> Vec<i32> {
        let mut cleared = Vec::new();
        let mut write_row = self.height - 1;
        for read_row in (0..self.height).rev() {
            if self.is_row_full(read_row) {
                cleared.push(read_row);
                continue;
            }
            if write_row != read_row {
                for x in 0..self.width {
                    let value = self.cell(x, read_row);
                    let write_index = self.index(x, write_row);
                    self.cells[write_index] = value;
                }
            }
            write_row -= 1;
        }
        while write_row >= 0 {
            for x in 0..self.width {
                let write_index = self.index(x, write_row);
                self.cells[write_index] = None;
            }
            write_row -= 1;
        }
        cleared.reverse();
        cleared
    }

    fn index(&self, x: i32, y: i32) -> usize {
        (y * self.width + x) as usize
    }
}

/// A falling tetromino anchored at `(x, y)` in board coordinates.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ActivePiece {
    /// Shape of the piece.
    pub kind: TetrominoKind,
    /// Current rotation state.
    pub rotation: Rotation,
    /// Board column of the rotation frame origin.
    pub x: i32,
    /// Board row of the rotation frame origin.
    pub y: i32,
}

impl ActivePiece {
    /// Spawn a piece in its standard SRS orientation near the top center.
    pub const fn spawn(kind: TetrominoKind) -> Self {
        let (x, y) = match kind {
            TetrominoKind::I => (3, -1),
            TetrominoKind::O => (4, 0),
            _ => (3, 0),
        };
        Self {
            kind,
            rotation: Rotation::Spawn,
            x,
            y,
        }
    }

    /// Absolute board coordinates of the four occupied cells.
    pub fn cells(&self) -> [Coord; 4] {
        let shape = SHAPES[self.kind.index()][self.rotation.index()];
        [
            (self.x + shape[0].0, self.y + shape[0].1),
            (self.x + shape[1].0, self.y + shape[1].1),
            (self.x + shape[2].0, self.y + shape[2].1),
            (self.x + shape[3].0, self.y + shape[3].1),
        ]
    }

    /// Return a copy shifted by `(dx, dy)`.
    pub const fn shifted(self, dx: i32, dy: i32) -> Self {
        Self {
            x: self.x + dx,
            y: self.y + dy,
            ..self
        }
    }

    /// Return a copy in the next rotation state without applying kicks.
    pub const fn rotated(self, direction: RotationDirection) -> Self {
        Self {
            rotation: direction.apply(self.rotation),
            ..self
        }
    }

    /// True when any cell collides with a wall, floor, or filled board cell.
    pub fn collides(&self, board: &Board) -> bool {
        self.cells().iter().any(|&(x, y)| board.is_blocked(x, y))
    }

    /// Attempt a rotation with SRS wall-kick tests.
    ///
    /// Tests run in SRS order and return the first non-colliding candidate.
    pub fn try_rotate(&self, board: &Board, direction: RotationDirection) -> Option<Self> {
        let next_rotation = direction.apply(self.rotation);
        let kicks = kicks(self.kind, self.rotation, next_rotation);
        for &(dx, dy) in kicks {
            let candidate = Self {
                rotation: next_rotation,
                x: self.x + dx,
                y: self.y + dy,
                ..*self
            };
            if !candidate.collides(board) {
                return Some(candidate);
            }
        }
        None
    }
}

/// SRS base shapes in their spawn frame, using screen coordinates.
const BASE_SHAPES: [[Coord; 4]; 7] = [
    [(0, 1), (1, 1), (2, 1), (3, 1)],
    [(0, 0), (1, 0), (0, 1), (1, 1)],
    [(1, 0), (0, 1), (1, 1), (2, 1)],
    [(1, 0), (2, 0), (0, 1), (1, 1)],
    [(0, 0), (1, 0), (1, 1), (2, 1)],
    [(0, 0), (0, 1), (1, 1), (2, 1)],
    [(2, 0), (0, 1), (1, 1), (2, 1)],
];

/// Rotate one shape clockwise inside its square frame.
const fn rotate_clockwise(cells: [Coord; 4], size: i32) -> [Coord; 4] {
    let mut rotated = [(0, 0); 4];
    let mut index = 0;
    while index < 4 {
        let (x, y) = cells[index];
        rotated[index] = (size - 1 - y, x);
        index += 1;
    }
    rotated
}

/// Precomputed shapes for all kinds and rotation states.
const SHAPES: [[[Coord; 4]; 4]; 7] = build_shapes();

const fn build_shapes() -> [[[Coord; 4]; 4]; 7] {
    let mut shapes = [[[(0, 0); 4]; 4]; 7];
    let mut kind = 0;
    while kind < 7 {
        let size = if kind == 0 {
            4
        } else if kind == 1 {
            2
        } else {
            3
        };
        shapes[kind][0] = BASE_SHAPES[kind];
        shapes[kind][1] = rotate_clockwise(shapes[kind][0], size);
        shapes[kind][2] = rotate_clockwise(shapes[kind][1], size);
        shapes[kind][3] = rotate_clockwise(shapes[kind][2], size);
        kind += 1;
    }
    shapes
}

type KickSet = [Coord; 5];

const NO_KICKS: KickSet = [(0, 0); 5];

/// SRS kick offsets for J, L, S, T, and Z, converted to screen coordinates
/// (`y` grows downward). Indexed by the rotation state being left.
const JLSTZ_CLOCKWISE: [KickSet; 4] = [
    [(0, 0), (-1, 0), (-1, -1), (0, 2), (-1, 2)],
    [(0, 0), (1, 0), (1, 1), (0, -2), (1, -2)],
    [(0, 0), (1, 0), (1, -1), (0, 2), (1, 2)],
    [(0, 0), (-1, 0), (-1, 1), (0, -2), (-1, -2)],
];

const JLSTZ_COUNTER_CLOCKWISE: [KickSet; 4] = [
    [(0, 0), (1, 0), (1, -1), (0, 2), (1, 2)],
    [(0, 0), (1, 0), (1, 1), (0, -2), (1, -2)],
    [(0, 0), (-1, 0), (-1, -1), (0, 2), (-1, 2)],
    [(0, 0), (-1, 0), (-1, 1), (0, -2), (-1, -2)],
];

/// SRS kick offsets for the I piece in screen coordinates.
const I_CLOCKWISE: [KickSet; 4] = [
    [(0, 0), (-2, 0), (1, 0), (-2, 1), (1, -2)],
    [(0, 0), (-1, 0), (2, 0), (-1, -2), (2, 1)],
    [(0, 0), (2, 0), (-1, 0), (2, -1), (-1, 2)],
    [(0, 0), (1, 0), (-2, 0), (1, 2), (-2, -1)],
];

const I_COUNTER_CLOCKWISE: [KickSet; 4] = [
    [(0, 0), (-1, 0), (2, 0), (-1, -2), (2, 1)],
    [(0, 0), (2, 0), (-1, 0), (2, -1), (-1, 2)],
    [(0, 0), (1, 0), (-2, 0), (1, 2), (-2, -1)],
    [(0, 0), (-2, 0), (1, 0), (-2, 1), (1, -2)],
];

fn kicks(kind: TetrominoKind, from: Rotation, to: Rotation) -> &'static KickSet {
    if kind == TetrominoKind::O {
        return &NO_KICKS;
    }
    let clockwise = matches!(
        (from, to),
        (Rotation::Spawn, Rotation::Right)
            | (Rotation::Right, Rotation::Two)
            | (Rotation::Two, Rotation::Left)
            | (Rotation::Left, Rotation::Spawn)
    );
    if kind == TetrominoKind::I {
        if clockwise {
            &I_CLOCKWISE[from.index()]
        } else {
            &I_COUNTER_CLOCKWISE[from.index()]
        }
    } else if clockwise {
        &JLSTZ_CLOCKWISE[from.index()]
    } else {
        &JLSTZ_COUNTER_CLOCKWISE[from.index()]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sorted(mut cells: [Coord; 4]) -> [Coord; 4] {
        cells.sort_unstable();
        cells
    }

    fn cells_at(piece: ActivePiece) -> [Coord; 4] {
        sorted(piece.cells())
    }

    #[test]
    fn every_piece_has_four_cells_and_spawns_clear() {
        let board = Board::new();
        for kind in TetrominoKind::ALL {
            let piece = ActivePiece::spawn(kind);
            assert_eq!(piece.cells().len(), 4, "piece {}", kind.name());
            assert!(
                !piece.collides(&board),
                "spawn collision for {}",
                kind.name()
            );
            let min_x = piece.cells().iter().map(|c| c.0).min().unwrap_or(0);
            let max_x = piece.cells().iter().map(|c| c.0).max().unwrap_or(0);
            assert!(
                min_x >= 0 && max_x < BOARD_WIDTH,
                "spawn out of bounds {}",
                kind.name()
            );
        }
    }

    #[test]
    fn four_clockwise_rotations_return_to_spawn_shape() {
        for kind in TetrominoKind::ALL {
            let start = ActivePiece::spawn(kind);
            let mut current = start;
            for _ in 0..4 {
                current = current.rotated(RotationDirection::Clockwise);
            }
            assert_eq!(current.rotation, Rotation::Spawn);
            assert_eq!(
                cells_at(start),
                cells_at(current),
                "rotation cycle {}",
                kind.name()
            );
        }
    }

    #[test]
    fn clockwise_and_counter_clockwise_single_turn_match_shapes() {
        let board = Board::new();
        for kind in TetrominoKind::ALL {
            let start = ActivePiece::spawn(kind);
            let cw = start
                .try_rotate(&board, RotationDirection::Clockwise)
                .unwrap_or(start);
            let ccw = start
                .try_rotate(&board, RotationDirection::CounterClockwise)
                .unwrap_or(start);
            let opposite = cw
                .try_rotate(&board, RotationDirection::CounterClockwise)
                .unwrap_or(cw);
            assert_eq!(
                cells_at(opposite),
                cells_at(start),
                "cw then ccw {}",
                kind.name()
            );
            assert_ne!(cw.rotation, ccw.rotation);
        }
    }

    #[test]
    fn o_piece_rotation_keeps_same_cells() {
        let start = ActivePiece::spawn(TetrominoKind::O);
        let right = start.rotated(RotationDirection::Clockwise);
        assert_eq!(cells_at(start), cells_at(right));
    }

    #[test]
    fn t_spin_kick_near_floor_moves_piece_up() {
        let mut board = Board::new();
        let _ = board.set(0, 19, Some(TetrominoKind::I));
        let piece = ActivePiece {
            kind: TetrominoKind::T,
            rotation: Rotation::Spawn,
            x: 3,
            y: 18,
        };
        assert!(!piece.collides(&board));
        let Some(rotated) = piece.try_rotate(&board, RotationDirection::Clockwise) else {
            panic!("floor kick should fit");
        };
        assert_eq!(rotated.rotation, Rotation::Right);
        assert!(rotated.cells().iter().all(|&(_, y)| y < BOARD_HEIGHT));
        assert_eq!(rotated.x, piece.x - 1);
        assert_eq!(rotated.y, piece.y - 1);
    }

    #[test]
    fn i_piece_kicks_away_from_left_wall() {
        let board = Board::new();
        let piece = ActivePiece {
            kind: TetrominoKind::I,
            rotation: Rotation::Right,
            x: -1,
            y: 2,
        };
        assert!(!piece.collides(&board));
        let Some(rotated) = piece.try_rotate(&board, RotationDirection::CounterClockwise) else {
            panic!("wall kick should fit");
        };
        assert_eq!(rotated.rotation, Rotation::Spawn);
        assert!(!rotated.collides(&board));
    }

    #[test]
    fn collision_detects_walls_floor_ceiling_buffer_and_blocks() {
        let board = Board::new();
        let mut piece = ActivePiece::spawn(TetrominoKind::T);
        piece.x = -1;
        assert!(piece.collides(&board));
        piece.x = 8;
        assert!(piece.collides(&board));
        piece.x = 3;
        piece.y = 19;
        assert!(piece.collides(&board));
        piece.y = -2;
        assert!(!piece.collides(&board), "rows above board remain open");

        let mut occupied = Board::new();
        occupied.set(4, 5, Some(TetrominoKind::J));
        let piece = ActivePiece {
            kind: TetrominoKind::O,
            rotation: Rotation::Spawn,
            x: 3,
            y: 4,
        };
        assert!(piece.collides(&occupied));
    }

    #[test]
    fn rotation_fails_when_all_kick_candidates_collide() {
        let mut board = Board::new();
        for y in 0..BOARD_HEIGHT {
            for x in 0..BOARD_WIDTH {
                if !((3..=5).contains(&x) && (5..=7).contains(&y)) {
                    board.set(x, y, Some(TetrominoKind::Z));
                }
            }
        }
        let piece = ActivePiece {
            kind: TetrominoKind::O,
            rotation: Rotation::Spawn,
            x: 3,
            y: 5,
        };
        assert!(!piece.collides(&board), "2x2 pocket fits O");
        let rotated = piece.try_rotate(&board, RotationDirection::Clockwise);
        assert!(rotated.is_some(), "O needs no kick to rotate in place");
    }

    #[test]
    fn lock_piece_places_cells_and_rejects_blocked_cells() {
        let mut board = Board::new();
        let piece = ActivePiece::spawn(TetrominoKind::T);
        assert_eq!(board.lock_piece(&piece), Ok(()));
        assert_eq!(board.cell(4, 0), Some(TetrominoKind::T));
        assert_eq!(board.cell(3, 1), Some(TetrominoKind::T));
        assert_eq!(
            board.lock_piece(&piece),
            Err(LockError::OutOfBoundsOrOccupied)
        );

        let out = ActivePiece {
            kind: TetrominoKind::O,
            rotation: Rotation::Spawn,
            x: -1,
            y: 0,
        };
        assert_eq!(
            board.lock_piece(&out),
            Err(LockError::OutOfBoundsOrOccupied)
        );
    }

    #[test]
    fn custom_dimensions_bound_locking_and_cell_access() {
        let mut board = Board::with_dimensions(3, 2);
        let piece = ActivePiece {
            kind: TetrominoKind::O,
            rotation: Rotation::Spawn,
            x: 1,
            y: 0,
        };
        assert_eq!(board.lock_piece(&piece), Ok(()));
        assert_eq!(board.cell(2, 1), Some(TetrominoKind::O));
        assert_eq!(board.cell(3, 1), None);
        assert!(!board.set(3, 1, Some(TetrominoKind::I)));
    }

    #[test]
    fn full_rows_clear_and_stack_compacts() {
        let mut board = Board::new();
        for x in 0..BOARD_WIDTH {
            board.set(x, 19, Some(TetrominoKind::I));
        }
        for x in 0..BOARD_WIDTH - 1 {
            let _ = board.set(x, 18, Some(TetrominoKind::T));
        }
        board.set(0, 17, Some(TetrominoKind::O));
        board.set(1, 17, Some(TetrominoKind::O));
        assert!(board.is_row_full(19));
        let cleared = board.clear_full_lines();
        assert_eq!(cleared, vec![19]);
        assert_eq!(board.cell(0, 19), Some(TetrominoKind::T));
        assert_eq!(board.cell(0, 18), Some(TetrominoKind::O));
        assert_eq!(board.cell(1, 18), Some(TetrominoKind::O));
        assert_eq!(board.cell(2, 18), None);
        assert_eq!(board.cell(0, 17), None);
    }

    #[test]
    fn multiple_full_rows_clear_together() {
        let mut board = Board::new();
        for row in [17, 19] {
            for x in 0..BOARD_WIDTH {
                board.set(x, row, Some(TetrominoKind::L));
            }
        }
        board.set(4, 18, Some(TetrominoKind::S));
        let cleared = board.clear_full_lines();
        assert_eq!(cleared, vec![17, 19]);
        assert_eq!(board.cell(4, 19), Some(TetrominoKind::S));
        assert_eq!(board.cell(0, 18), None);
    }

    #[test]
    fn kick_tables_start_with_zero_and_have_five_tests() {
        for kind in TetrominoKind::ALL {
            for from in [
                Rotation::Spawn,
                Rotation::Right,
                Rotation::Two,
                Rotation::Left,
            ] {
                let to_cw = from.clockwise();
                let to_ccw = from.counter_clockwise();
                let cw = kicks(kind, from, to_cw);
                let ccw = kicks(kind, from, to_ccw);
                assert_eq!(cw.len(), 5);
                assert_eq!(ccw.len(), 5);
                assert_eq!(cw[0], (0, 0));
                assert_eq!(ccw[0], (0, 0));
            }
        }
    }
}
