//! Release invariants across the ten-level campaign and public helpers.

use std::collections::BTreeSet;

use tetris3d::theme::{Theme, level_name};
use tetris3d::ui::{format_score, goal_progress, preview_cells};
use tetris3d::{Game, LEVEL_COUNT, LevelSpec, TetrominoKind};

#[test]
fn release_level_table_is_monotonic_and_fully_named() {
    assert_eq!(LEVEL_COUNT, 10);
    let specs = LevelSpec::all();
    assert_eq!(specs.len(), usize::from(LEVEL_COUNT));

    let mut previous_goal = 0;
    let mut previous_gravity = u32::MAX;
    let mut previous_soft_drop = u32::MAX;
    let mut names = BTreeSet::new();
    let mut accents = BTreeSet::new();

    for (index, spec) in specs.iter().enumerate() {
        let level = spec.level;
        assert_eq!(usize::from(level), index + 1);
        assert!(spec.goal_lines > previous_goal);
        assert!(spec.gravity_ms < previous_gravity);
        assert!(spec.soft_drop_ms < previous_soft_drop);
        assert!(spec.soft_drop_ms < spec.gravity_ms);
        previous_goal = spec.goal_lines;
        previous_gravity = spec.gravity_ms;
        previous_soft_drop = spec.soft_drop_ms;

        let name = level_name(level);
        assert!(!name.is_empty());
        assert!(names.insert(name));
        let accent = Theme::for_level(level).frame_accent;
        assert!(accents.insert((
            accent.r.to_bits(),
            accent.g.to_bits(),
            accent.b.to_bits(),
            accent.a.to_bits(),
        )));
    }

    assert_eq!(names.len(), 10);
    assert_eq!(accents.len(), 10);
    assert_eq!(level_name(0), level_name(1));
    assert_eq!(level_name(LEVEL_COUNT + 1), level_name(LEVEL_COUNT));
}

#[test]
fn release_game_starts_every_level_with_its_spec() {
    for spec in LevelSpec::all() {
        let mut game = Game::new(u64::from(spec.level) * 101);
        assert!(game.start_run(spec.level));
        assert_eq!(game.level(), spec.level);
        assert_eq!(game.level_spec(), *spec);
        assert_eq!(game.lines_goal(), spec.goal_lines);
        assert_eq!(game.lines_in_level(), 0);
        assert_eq!(game.lines_total(), 0);
        assert_eq!(game.score(), 0);
        assert_eq!(game.next_preview().len(), 3);
    }
}

#[test]
fn release_ui_helpers_stay_within_documented_ranges() {
    assert_eq!(format_score(0), "0000000");
    assert_eq!(format_score(12_345), "0012345");
    assert_eq!(goal_progress(0, 10), 0.0);
    assert_eq!(goal_progress(5, 10), 0.5);
    assert_eq!(goal_progress(25, 10), 1.0);
    assert_eq!(goal_progress(1, 0), 0.0);

    for kind in TetrominoKind::ALL {
        let cells = preview_cells(kind);
        assert_eq!(cells.len(), 4);
        assert!(cells.iter().all(|&(x, y)| x >= 0 && y >= 0));
        let unique: BTreeSet<_> = cells.iter().copied().collect();
        assert_eq!(unique.len(), 4);
    }
}
