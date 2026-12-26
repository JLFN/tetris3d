//! Tetris 3D desktop entry point.
//!
//! Runs a macroquad frame loop that forwards keyboard input to the
//! rules-backed [`Game`] state machine, triggers visual effects on hard drops
//! and line clears, and draws the 3D scene plus the screen-space HUD and
//! overlays. The environment variable `TETRIS3D_PROBE_MS` requests an
//! automatic exit after that many milliseconds, which supports launch probes.

use std::time::{SystemTime, UNIX_EPOCH};

use macroquad::prelude::*;
use tetris3d::render::{Effects, Renderer};
use tetris3d::theme::Theme;
use tetris3d::ui;
use tetris3d::{BOARD_HEIGHT, BOARD_WIDTH, Game, GamePhase, I18n};

/// Environment variable naming an optional auto-exit delay in milliseconds.
const PROBE_MS_ENV: &str = "TETRIS3D_PROBE_MS";

fn window_conf() -> Conf {
    Conf {
        window_title: I18n::load().text("window_title"),
        window_width: 1280,
        window_height: 900,
        high_dpi: true,
        sample_count: 4,
        window_resizable: true,
        ..Default::default()
    }
}

fn seed_from_clock() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_nanos() as u64)
        .unwrap_or(0x5EED_1234_ABCD_EF01)
}

/// Rows that would be full if the active piece landed at its ghost position.
///
/// Used to place line-clear bursts on the rows that a lock is about to clear.
fn full_rows_with_ghost(game: &Game) -> Vec<i32> {
    let ghost_cells = game.ghost_piece().map(|piece| piece.cells());
    let board = game.board();
    (0..BOARD_HEIGHT)
        .filter(|&row| {
            (0..BOARD_WIDTH).all(|column| {
                board.cell(column, row).is_some()
                    || ghost_cells
                        .as_ref()
                        .is_some_and(|cells| cells.contains(&(column, row)))
            })
        })
        .collect()
}

fn handle_input(game: &mut Game, effects: &mut Effects, i18n: &mut I18n) {
    if is_key_pressed(KeyCode::F1) {
        i18n.toggle_language();
        return;
    }
    match game.phase() {
        GamePhase::Title => {
            if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter) {
                game.start_run(1);
            } else if is_key_pressed(KeyCode::L) {
                game.open_level_select();
            }
        }
        GamePhase::LevelSelect => {
            if is_key_pressed(KeyCode::Up) {
                game.level_select_step(-1);
            }
            if is_key_pressed(KeyCode::Down) {
                game.level_select_step(1);
            }
            if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter) {
                game.confirm_level_select();
            }
        }
        GamePhase::Playing => {
            if is_key_pressed(KeyCode::Left) {
                game.move_left();
            }
            if is_key_pressed(KeyCode::Right) {
                game.move_right();
            }
            if is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::X) {
                game.rotate_clockwise();
            }
            if is_key_pressed(KeyCode::Z) {
                game.rotate_counter_clockwise();
            }
            if is_key_pressed(KeyCode::Down) {
                game.soft_drop_step();
            }
            if is_key_pressed(KeyCode::Space) {
                let rows = full_rows_with_ghost(game);
                let lines_before = game.lines_total();
                let distance = game.hard_drop();
                if distance > 0 {
                    effects.trigger_hard_drop(distance);
                }
                if game.lines_total() > lines_before {
                    effects.trigger_line_clear(&rows);
                }
            }
            if is_key_pressed(KeyCode::C) {
                game.hold_piece();
            }
            if is_key_pressed(KeyCode::P) || is_key_pressed(KeyCode::Escape) {
                game.toggle_pause();
            }
            if is_key_pressed(KeyCode::R) {
                game.restart();
            }
        }
        GamePhase::Paused => {
            if is_key_pressed(KeyCode::P)
                || is_key_pressed(KeyCode::Escape)
                || is_key_pressed(KeyCode::Enter)
            {
                game.toggle_pause();
            }
            if is_key_pressed(KeyCode::R) {
                game.restart();
            }
        }
        GamePhase::LevelClear => {
            if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
                game.advance_from_level_clear();
            }
        }
        GamePhase::GameOver | GamePhase::Victory => {
            if is_key_pressed(KeyCode::R)
                || is_key_pressed(KeyCode::Enter)
                || is_key_pressed(KeyCode::KpEnter)
            {
                game.restart();
            }
        }
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut game = Game::new(seed_from_clock());
    let mut renderer = Renderer::new(Theme::default());
    let mut effects = Effects::new();
    let mut i18n = I18n::load();
    let probe_ms = std::env::var(PROBE_MS_ENV)
        .ok()
        .and_then(|value| value.parse::<f64>().ok());
    let started = get_time();

    loop {
        handle_input(&mut game, &mut effects, &mut i18n);
        let lines_after_input = game.lines_total();
        let pending_rows = full_rows_with_ghost(&game);
        let dt_ms = (get_frame_time() * 1000.0).clamp(0.0, 100.0);
        let soft_drop = game.phase() == GamePhase::Playing && is_key_down(KeyCode::Down);
        game.update(dt_ms, soft_drop);
        if game.lines_total() > lines_after_input {
            effects.trigger_line_clear(&pending_rows);
        }
        effects.advance(dt_ms / 1000.0);

        let elapsed = get_time() as f32;
        renderer.draw(&game, elapsed, &effects);
        ui::draw(&game, elapsed, &i18n);
        next_frame().await;

        if let Some(limit) = probe_ms
            && (get_time() - started) * 1000.0 >= limit
        {
            break;
        }
    }
}
