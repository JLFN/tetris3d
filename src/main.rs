//! Tetris 3D desktop entry point.
//!
//! Runs a minimal macroquad frame loop that forwards keyboard input to the
//! rules-backed [`Game`] state machine and draws the scene through
//! [`Renderer`]. The environment variable `TETRIS3D_PROBE_MS` requests an
//! automatic exit after that many milliseconds, which supports launch probes.

use std::time::{SystemTime, UNIX_EPOCH};

use macroquad::prelude::*;
use tetris3d::render::Renderer;
use tetris3d::theme::Theme;
use tetris3d::{Game, GamePhase};

/// Environment variable naming an optional auto-exit delay in milliseconds.
const PROBE_MS_ENV: &str = "TETRIS3D_PROBE_MS";

fn window_conf() -> Conf {
    Conf {
        window_title: "Tetris 3D".to_owned(),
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

fn handle_input(game: &mut Game) {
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
                game.hard_drop();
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
            if is_key_pressed(KeyCode::R) {
                game.restart();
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
    let renderer = Renderer::new(Theme::default());
    let probe_ms = std::env::var(PROBE_MS_ENV)
        .ok()
        .and_then(|value| value.parse::<f64>().ok());
    let started = get_time();

    loop {
        handle_input(&mut game);
        let dt_ms = (get_frame_time() * 1000.0).clamp(0.0, 100.0);
        let soft_drop = game.phase() == GamePhase::Playing && is_key_down(KeyCode::Down);
        game.update(dt_ms, soft_drop);
        renderer.draw(&game, get_time() as f32);
        next_frame().await;

        if let Some(limit) = probe_ms
            && (get_time() - started) * 1000.0 >= limit
        {
            break;
        }
    }
}
