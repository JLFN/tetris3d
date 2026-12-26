//! Tetris 3D rules engine library.
//!
//! The crate exposes a deterministic, rendering-independent rules foundation
//! for a classic ten-column by twenty-row Tetris board, plus JSON-backed
//! localization for the desktop interface. The binary uses the same public
//! APIs for rendering, input, and language selection.

#![deny(missing_docs)]
#![forbid(unsafe_code)]

pub mod game;
pub mod graphics;
pub mod i18n;
pub mod render;
pub mod rules;
pub mod theme;
pub mod ui;

pub use game::{
    Game, GamePhase, HARD_DROP_POINTS_PER_CELL, LEVEL_COUNT, LINE_CLEAR_BASE_POINTS, LOCK_DELAY_MS,
    LevelSpec, MAX_LOCK_RESETS, PieceQueue, SOFT_DROP_POINTS_PER_CELL,
};
pub use i18n::{I18n, Language};
pub use rules::{
    ActivePiece, BOARD_HEIGHT, BOARD_WIDTH, Board, LockError, Rotation, RotationDirection,
    TetrominoKind,
};
