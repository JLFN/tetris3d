//! Tetris 3D rules engine library.
//!
//! The crate exposes a deterministic, rendering-independent rules foundation
//! for a classic ten-column by twenty-row Tetris board. The desktop binary
//! uses the same public API for rendering and input.

#![deny(missing_docs)]
#![forbid(unsafe_code)]

pub mod rules;

pub use rules::{
    ActivePiece, BOARD_HEIGHT, BOARD_WIDTH, Board, LockError, Rotation, RotationDirection,
    TetrominoKind,
};
