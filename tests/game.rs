//! Integration tests for the public gameplay engine API.

use tetris3d::{
    ActivePiece, Game, GamePhase, HARD_DROP_POINTS_PER_CELL, LEVEL_COUNT, LINE_CLEAR_BASE_POINTS,
    LOCK_DELAY_MS, LevelSpec, MAX_LOCK_RESETS, PieceQueue, SOFT_DROP_POINTS_PER_CELL,
    TetrominoKind,
};

#[test]
fn public_level_specs_cover_all_ten_levels() {
    assert_eq!(LEVEL_COUNT, 10);
    assert_eq!(LevelSpec::all().len(), 10);
    let mut last_gravity = u32::MAX;
    for level in 1..=LEVEL_COUNT {
        let Some(spec) = LevelSpec::for_level(level) else {
            panic!("level {level} must have a specification");
        };
        assert_eq!(spec.level, level);
        assert!(spec.gravity_ms < last_gravity);
        assert!(spec.soft_drop_ms < spec.gravity_ms);
        last_gravity = spec.gravity_ms;
    }
    assert!(LevelSpec::for_level(0).is_none());
    assert!(LevelSpec::for_level(LEVEL_COUNT + 1).is_none());
    assert_eq!(LOCK_DELAY_MS, 500.0);
    assert_eq!(MAX_LOCK_RESETS, 15);
    assert_eq!(SOFT_DROP_POINTS_PER_CELL, 1);
    assert_eq!(HARD_DROP_POINTS_PER_CELL, 2);
    assert_eq!(LINE_CLEAR_BASE_POINTS, [0, 100, 300, 500, 800]);
    let _ = ActivePiece::spawn(TetrominoKind::T);
}

#[test]
fn title_level_select_and_run_flow_through_public_api() {
    let mut game = Game::new(2026);
    assert_eq!(game.phase(), GamePhase::Title);
    assert_eq!(game.level(), 1);
    assert_eq!(game.unlocked_level(), 1);
    assert_eq!(game.selected_level(), 1);
    assert!(game.active_piece().is_none());
    assert!(!game.toggle_pause());
    assert_eq!(game.hard_drop(), 0);

    assert!(game.open_level_select());
    assert_eq!(game.phase(), GamePhase::LevelSelect);
    assert!(!game.open_level_select());
    assert!(!game.select_level(2));
    assert!(game.select_level(1));
    assert!(game.confirm_level_select());
    assert_eq!(game.phase(), GamePhase::Playing);
    assert_eq!(game.level(), 1);
    assert_eq!(game.lines_goal(), 5);

    assert!(game.toggle_pause());
    assert_eq!(game.phase(), GamePhase::Paused);
    assert!(game.toggle_pause());
    assert_eq!(game.phase(), GamePhase::Playing);
}

#[test]
fn deterministic_previews_and_hold_match_same_seed() {
    let mut first = Game::new(4242);
    let mut second = Game::new(4242);
    assert!(first.start_run(1));
    assert!(second.start_run(1));
    let Some(first_active) = first.active_piece() else {
        panic!("active piece expected");
    };
    let Some(second_active) = second.active_piece() else {
        panic!("active piece expected");
    };
    assert_eq!(first_active, second_active);
    assert_eq!(first.next_preview(), second.next_preview());
    assert_eq!(first.next_preview()[0], second.next_preview()[0]);

    let held_kind = first_active.kind;
    assert!(first.hold_piece());
    assert!(second.hold_piece());
    assert_eq!(first.held_piece(), Some(held_kind));
    assert_eq!(first.held_piece(), second.held_piece());
    assert_eq!(first.active_piece(), second.active_piece());
    assert!(!first.can_hold());

    let queue = PieceQueue::new(4242);
    let preview = queue.peek(21);
    assert_eq!(preview.len(), 21);
    for bag in preview.chunks(7) {
        let mut sorted = bag.to_vec();
        sorted.sort_unstable_by_key(|kind| kind.index());
        assert_eq!(sorted, TetrominoKind::ALL.to_vec());
    }
}

#[test]
fn ghost_drop_movement_and_soft_drop_work_through_public_api() {
    let mut game = Game::new(99);
    assert!(game.start_run(1));
    let Some(active) = game.active_piece() else {
        panic!("active piece expected");
    };
    let Some(ghost) = game.ghost_piece() else {
        panic!("ghost expected");
    };
    assert!(ghost.y >= active.y);
    assert!(!ghost.collides(game.board()));
    assert!(ghost.shifted(0, 1).collides(game.board()));

    let before_x = active.x;
    assert!(game.move_left());
    let Some(left) = game.active_piece() else {
        panic!("active piece expected");
    };
    assert_eq!(left.x, before_x - 1);
    assert!(game.move_right());
    let Some(right) = game.active_piece() else {
        panic!("active piece expected");
    };
    assert_eq!(right.x, before_x);

    let moved = game.soft_drop_step();
    assert!(moved);
    assert_eq!(game.score(), SOFT_DROP_POINTS_PER_CELL);

    game.update(game.level_spec().gravity_ms as f32, false);
    let Some(dropped_by_gravity) = game.active_piece() else {
        panic!("active piece expected");
    };
    assert!(dropped_by_gravity.y > right.y);

    let Some(ghost_before) = game.ghost_piece() else {
        panic!("ghost expected");
    };
    let Some(current) = game.active_piece() else {
        panic!("active piece expected");
    };
    let distance = ghost_before.y - current.y;
    let score_before_drop = game.score();
    let hard_drop_distance = game.hard_drop();
    assert_eq!(hard_drop_distance as i32, distance);
    assert_eq!(
        game.score(),
        score_before_drop + u64::from(hard_drop_distance) * HARD_DROP_POINTS_PER_CELL
    );
    let locked = game
        .board()
        .cells()
        .iter()
        .filter(|cell| cell.is_some())
        .count();
    assert_eq!(locked, 4);
    assert!(game.can_hold());
}

#[test]
fn restart_and_pause_behave_through_public_api() {
    let mut game = Game::new(55);
    assert!(!game.restart());
    assert!(game.start_run(4));
    let Some(first) = game.active_piece() else {
        panic!("active piece expected");
    };
    game.hard_drop();
    assert!(game.toggle_pause());
    let before_pause = game.active_piece();
    game.update(1_000.0, true);
    assert_eq!(game.active_piece(), before_pause);
    assert!(game.restart());
    assert_eq!(game.phase(), GamePhase::Playing);
    assert_eq!(game.level(), 4);
    assert_eq!(game.score(), 0);
    let Some(reset_piece) = game.active_piece() else {
        panic!("active piece expected");
    };
    assert_eq!(reset_piece, ActivePiece::spawn(first.kind));
    game.move_right();
    game.rotate_clockwise();
    assert_eq!(game.phase(), GamePhase::Playing);
}
