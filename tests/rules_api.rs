//! Public API checks for the Phase 1 rules foundation.

use tetris3d::{
    ActivePiece, BOARD_HEIGHT, BOARD_WIDTH, Board, LockError, Rotation, RotationDirection,
    TetrominoKind,
};

#[test]
fn public_api_spawns_all_pieces_on_an_empty_board() {
    let board = Board::new();
    assert_eq!(board.width(), BOARD_WIDTH);
    assert_eq!(board.height(), BOARD_HEIGHT);
    assert_eq!(TetrominoKind::ALL.len(), 7);
    for kind in TetrominoKind::ALL {
        let piece = ActivePiece::spawn(kind);
        assert_eq!(piece.cells().len(), 4);
        assert!(!piece.collides(&board));
    }
}

#[test]
fn public_api_rotation_and_lock_roundtrip() {
    let board = Board::new();
    let piece = ActivePiece {
        kind: TetrominoKind::L,
        rotation: Rotation::Spawn,
        x: 3,
        y: 3,
    };
    let Some(kicked) = piece.try_rotate(&board, RotationDirection::Clockwise) else {
        panic!("empty board accepts rotation");
    };
    assert_eq!(kicked.rotation, Rotation::Right);

    let mut board = Board::new();
    assert_eq!(board.lock_piece(&kicked), Ok(()));
    assert_eq!(
        board.cell(kicked.x + 1, kicked.y + 1),
        Some(TetrominoKind::L)
    );
}

#[test]
fn public_api_clears_a_completed_row() {
    let mut board = Board::new();
    for x in 0..BOARD_WIDTH {
        assert!(board.set(x, BOARD_HEIGHT - 1, Some(TetrominoKind::O)));
    }
    assert!(board.is_row_full(BOARD_HEIGHT - 1));
    assert_eq!(board.clear_full_lines(), vec![BOARD_HEIGHT - 1]);
    assert!(!board.is_row_full(BOARD_HEIGHT - 1));

    let out_of_bounds = ActivePiece::spawn(TetrominoKind::I).shifted(-10, 0);
    assert_eq!(
        Board::new().lock_piece(&out_of_bounds),
        Err(LockError::OutOfBoundsOrOccupied)
    );
}

#[test]
fn public_api_rejects_locking_above_visible_board() {
    let mut board = Board::new();
    let piece = ActivePiece {
        kind: TetrominoKind::O,
        rotation: Rotation::Spawn,
        x: 4,
        y: -1,
    };
    assert!(piece.cells().iter().any(|&(_, y)| y < 0));
    assert_eq!(
        board.lock_piece(&piece),
        Err(LockError::OutOfBoundsOrOccupied)
    );
    assert!(board.cells().iter().all(Option::is_none));
}
