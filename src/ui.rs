//! Screen-space presentation layer for the Tetris 3D desktop client.
//!
//! This module draws the heads-up display, piece previews, title screen,
//! level-select screen, and modal overlays directly in screen space after the
//! 3D scene has been rendered. It reads immutable [`Game`] state only and
//! never advances the rules engine.

use macroquad::prelude::*;

use crate::game::{Game, GamePhase, LEVEL_COUNT, LevelSpec};
use crate::i18n::I18n;
use crate::rules::{ActivePiece, TetrominoKind};
use crate::theme::{Theme, mix_color, shade, with_alpha};

/// Return the four cells of a tetromino normalized for a preview widget.
///
/// The cells are translated so the top-left corner of their bounding box is
/// the origin and then sorted in row-major order, so preview layout is
/// deterministic for every kind.
pub fn preview_cells(kind: TetrominoKind) -> Vec<(i32, i32)> {
    let spawn = ActivePiece::spawn(kind);
    let cells = spawn.cells();
    let min_x = cells.iter().map(|cell| cell.0).min().unwrap_or(0);
    let min_y = cells.iter().map(|cell| cell.1).min().unwrap_or(0);
    let mut normalized: Vec<(i32, i32)> = cells
        .iter()
        .map(|cell| (cell.0 - min_x, cell.1 - min_y))
        .collect();
    normalized.sort_by_key(|cell| (cell.1, cell.0));
    normalized
}

/// Format a score as a seven-digit zero-padded string for the HUD.
pub fn format_score(score: u64) -> String {
    format!("{score:07}")
}

/// Fraction of the level goal completed, clamped to the zero-to-one range.
pub fn goal_progress(lines_in_level: u32, goal: u32) -> f32 {
    if goal == 0 {
        return 0.0;
    }
    (lines_in_level as f32 / goal as f32).clamp(0.0, 1.0)
}

/// Draw the HUD or full-screen overlay that matches the current game phase.
pub fn draw(game: &Game, elapsed: f32, i18n: &I18n) {
    let scale = ui_scale();
    match game.phase() {
        GamePhase::Title => draw_title(elapsed, scale, i18n),
        GamePhase::LevelSelect => draw_level_select(game, elapsed, scale, i18n),
        GamePhase::Playing => {
            let theme = Theme::for_level(game.level());
            draw_hud(game, scale, &theme, i18n);
        }
        GamePhase::Paused | GamePhase::LevelClear | GamePhase::GameOver | GamePhase::Victory => {
            let theme = Theme::for_level(game.level());
            draw_hud(game, scale, &theme, i18n);
            draw_modal(game, elapsed, scale, &theme, i18n);
        }
    }
}

fn ui_scale() -> f32 {
    let width = screen_width();
    let height = screen_height();
    (width / 1280.0).min(height / 900.0).clamp(0.7, 1.6)
}

fn text_size(size: f32) -> u16 {
    size.round().max(8.0) as u16
}

fn text_width(text: &str, size: f32) -> f32 {
    measure_text(text, None, text_size(size), 1.0).width
}

fn draw_text_at(text: &str, x: f32, y: f32, size: f32, color: Color) {
    let dims = measure_text(text, None, text_size(size), 1.0);
    draw_text(text, x, y + dims.offset_y, size, color);
}

fn draw_text_centered(text: &str, center_x: f32, y: f32, size: f32, color: Color) {
    let width = text_width(text, size);
    draw_text_at(text, center_x - width * 0.5, y, size, color);
}

fn draw_text_right(text: &str, right_x: f32, y: f32, size: f32, color: Color) {
    let width = text_width(text, size);
    draw_text_at(text, right_x - width, y, size, color);
}

fn draw_panel(x: f32, y: f32, width: f32, height: f32, fill: Color, border: Color) {
    draw_rectangle(
        x + 4.0,
        y + 5.0,
        width,
        height,
        Color::new(0.0, 0.0, 0.0, 0.28),
    );
    draw_rectangle(x, y, width, height, fill);
    draw_rectangle_lines(x, y, width, height, 1.5, border);
    draw_rectangle(x, y, width, 2.5, with_alpha(border, border.a.min(0.9)));
}

fn draw_piece_preview(
    kind: TetrominoKind,
    center_x: f32,
    center_y: f32,
    cell: f32,
    alpha: f32,
    theme: &Theme,
) {
    let cells = preview_cells(kind);
    let max_x = cells.iter().map(|cell| cell.0).max().unwrap_or(0);
    let max_y = cells.iter().map(|cell| cell.1).max().unwrap_or(0);
    let total_width = (max_x + 1) as f32 * cell;
    let total_height = (max_y + 1) as f32 * cell;
    let origin_x = center_x - total_width * 0.5;
    let origin_y = center_y - total_height * 0.5;
    let base = theme.piece_color(kind);
    let white = Color::new(1.0, 1.0, 1.0, 1.0);
    let gap = (cell * 0.10).max(1.5);
    let inset = (cell * 0.14).max(1.0);
    let highlight_height = (cell * 0.10).max(1.0);

    for (x, y) in cells {
        let px = origin_x + x as f32 * cell + gap * 0.5;
        let py = origin_y + y as f32 * cell + gap * 0.5;
        let size = cell - gap;
        draw_rectangle(px, py, size, size, with_alpha(shade(base, 0.82), alpha));
        draw_rectangle(
            px + inset,
            py + inset,
            size - inset * 2.0,
            size - inset * 2.0,
            with_alpha(mix_color(base, white, 0.18), alpha),
        );
        draw_rectangle(
            px + inset,
            py + inset,
            size - inset * 2.0,
            highlight_height,
            with_alpha(white, alpha * 0.30),
        );
    }
}

fn draw_hud(game: &Game, scale: f32, theme: &Theme, i18n: &I18n) {
    let width = screen_width();
    let height = screen_height();
    let margin = 24.0 * scale;
    let panel_width = 210.0 * scale;
    let left_x = margin;
    let right_x = width - margin - panel_width;
    let gap = 10.0 * scale;
    let top = 26.0 * scale;
    let accent = theme.frame_accent;
    let panel_fill = Color::new(0.020, 0.030, 0.055, 0.74);
    let border = with_alpha(accent, 0.50);

    let score_height = 92.0 * scale;
    draw_panel(left_x, top, panel_width, score_height, panel_fill, border);
    draw_score_panel(game, left_x, top, panel_width, scale, theme, i18n);

    let level_y = top + score_height + gap;
    let level_height = 92.0 * scale;
    draw_panel(
        left_x,
        level_y,
        panel_width,
        level_height,
        panel_fill,
        border,
    );
    draw_level_panel(game, left_x, level_y, panel_width, scale, theme, i18n);

    let lines_y = level_y + level_height + gap;
    let lines_height = 104.0 * scale;
    draw_panel(
        left_x,
        lines_y,
        panel_width,
        lines_height,
        panel_fill,
        border,
    );
    draw_lines_panel(game, left_x, lines_y, panel_width, scale, theme, i18n);

    let hold_y = lines_y + lines_height + gap;
    let hold_height = 130.0 * scale;
    draw_panel(left_x, hold_y, panel_width, hold_height, panel_fill, border);
    draw_hold_panel(game, left_x, hold_y, panel_width, hold_height, scale, i18n);

    let next_height = 300.0 * scale;
    draw_panel(right_x, top, panel_width, next_height, panel_fill, border);
    draw_next_panel(game, right_x, top, panel_width, next_height, scale, i18n);

    draw_controls_footer(width, height, scale, theme, i18n);
}

fn draw_score_panel(
    game: &Game,
    x: f32,
    y: f32,
    panel_width: f32,
    scale: f32,
    theme: &Theme,
    i18n: &I18n,
) {
    let pad = 14.0 * scale;
    let muted = with_alpha(Color::new(0.72, 0.80, 0.90, 1.0), 0.75);
    let bright = mix_color(Color::new(0.95, 0.98, 1.0, 1.0), theme.frame_accent, 0.12);
    draw_text_at(&i18n.text("score"), x + pad, y + pad, 13.0 * scale, muted);
    draw_text_at(
        &format_score(game.score()),
        x + pad,
        y + pad + 20.0 * scale,
        31.0 * scale,
        bright,
    );
    draw_text_right(
        &i18n.text("points"),
        x + panel_width - pad,
        y + pad + 32.0 * scale,
        11.0 * scale,
        muted,
    );
}

fn draw_level_panel(
    game: &Game,
    x: f32,
    y: f32,
    panel_width: f32,
    scale: f32,
    theme: &Theme,
    i18n: &I18n,
) {
    let pad = 14.0 * scale;
    let muted = with_alpha(Color::new(0.72, 0.80, 0.90, 1.0), 0.75);
    let bright = mix_color(Color::new(0.95, 0.98, 1.0, 1.0), theme.frame_accent, 0.20);
    draw_text_at(&i18n.text("level"), x + pad, y + pad, 13.0 * scale, muted);
    draw_text_at(
        &format!("{:02} / {:02}", game.level(), LEVEL_COUNT),
        x + pad,
        y + pad + 19.0 * scale,
        27.0 * scale,
        bright,
    );
    draw_text_at(
        &i18n.level_name(game.level()),
        x + pad,
        y + pad + 54.0 * scale,
        11.0 * scale,
        with_alpha(theme.frame_accent, 0.90),
    );
    draw_text_right(
        &i18n.format(
            "gravity_ms",
            &[("value", game.level_spec().gravity_ms.to_string())],
        ),
        x + panel_width - pad,
        y + pad + 20.0 * scale,
        11.0 * scale,
        muted,
    );
}

fn draw_lines_panel(
    game: &Game,
    x: f32,
    y: f32,
    panel_width: f32,
    scale: f32,
    theme: &Theme,
    i18n: &I18n,
) {
    let pad = 14.0 * scale;
    let muted = with_alpha(Color::new(0.72, 0.80, 0.90, 1.0), 0.75);
    let bright = mix_color(Color::new(0.95, 0.98, 1.0, 1.0), theme.frame_accent, 0.10);
    let accent = theme.frame_accent;
    let goal = game.lines_goal();
    let progress = goal_progress(game.lines_in_level(), goal);

    draw_text_at(&i18n.text("lines"), x + pad, y + pad, 13.0 * scale, muted);
    draw_text_at(
        &format!("{:03}", game.lines_total()),
        x + pad,
        y + pad + 18.0 * scale,
        29.0 * scale,
        bright,
    );
    let goal_label_y = y + 64.0 * scale;
    draw_text_at(
        &i18n.text("goal"),
        x + pad,
        goal_label_y,
        11.0 * scale,
        muted,
    );
    draw_text_right(
        &format!("{} / {}", game.lines_in_level(), goal),
        x + panel_width - pad,
        goal_label_y,
        12.0 * scale,
        with_alpha(accent, 0.95),
    );

    let bar_x = x + pad;
    let bar_y = y + 84.0 * scale;
    let bar_width = panel_width - pad * 2.0;
    let bar_height = 8.0 * scale;
    draw_rectangle(
        bar_x,
        bar_y,
        bar_width,
        bar_height,
        with_alpha(Color::new(1.0, 1.0, 1.0, 1.0), 0.12),
    );
    if progress > 0.0 {
        draw_rectangle(
            bar_x,
            bar_y,
            bar_width * progress,
            bar_height,
            with_alpha(accent, 0.95),
        );
    }
    draw_rectangle_lines(
        bar_x,
        bar_y,
        bar_width,
        bar_height,
        1.0,
        with_alpha(accent, 0.55),
    );
}

fn draw_hold_panel(
    game: &Game,
    x: f32,
    y: f32,
    panel_width: f32,
    panel_height: f32,
    scale: f32,
    i18n: &I18n,
) {
    let theme = Theme::for_level(game.level());
    let pad = 14.0 * scale;
    let muted = with_alpha(Color::new(0.72, 0.80, 0.90, 1.0), 0.75);
    let accent = theme.frame_accent;
    let slot_ready = game.can_hold();
    draw_text_at(&i18n.text("hold"), x + pad, y + pad, 13.0 * scale, muted);
    if !slot_ready {
        draw_text_right(
            &i18n.text("used"),
            x + panel_width - pad,
            y + pad,
            11.0 * scale,
            with_alpha(accent, 0.72),
        );
    }

    let slot_x = x + pad;
    let slot_y = y + 38.0 * scale;
    let slot_width = panel_width - pad * 2.0;
    let slot_height = panel_height - 38.0 * scale - pad;
    let slot_border = if slot_ready {
        with_alpha(accent, 0.42)
    } else {
        with_alpha(Color::new(0.60, 0.68, 0.78, 1.0), 0.25)
    };
    draw_rectangle(
        slot_x,
        slot_y,
        slot_width,
        slot_height,
        Color::new(0.012, 0.020, 0.040, 0.78),
    );
    draw_rectangle_lines(slot_x, slot_y, slot_width, slot_height, 1.2, slot_border);

    match game.held_piece() {
        Some(kind) => {
            let alpha = if slot_ready { 1.0 } else { 0.38 };
            draw_piece_preview(
                kind,
                slot_x + slot_width * 0.5,
                slot_y + slot_height * 0.5,
                16.0 * scale,
                alpha,
                &theme,
            );
        }
        None => {
            draw_text_centered(
                &i18n.text("empty"),
                slot_x + slot_width * 0.5,
                slot_y + slot_height * 0.5 - 7.0 * scale,
                13.0 * scale,
                with_alpha(muted, 0.55),
            );
        }
    }
}

fn draw_next_panel(
    game: &Game,
    x: f32,
    y: f32,
    panel_width: f32,
    panel_height: f32,
    scale: f32,
    i18n: &I18n,
) {
    let theme = Theme::for_level(game.level());
    let pad = 14.0 * scale;
    let muted = with_alpha(Color::new(0.72, 0.80, 0.90, 1.0), 0.75);
    let accent = theme.frame_accent;
    draw_text_at(&i18n.text("next"), x + pad, y + pad, 13.0 * scale, muted);

    let preview = game.next_preview();
    let slot_gap = 8.0 * scale;
    let slots_top = y + 38.0 * scale;
    let slots_height = panel_height - 38.0 * scale - pad;
    let slot_height = (slots_height - slot_gap * 2.0) / 3.0;
    let slot_x = x + pad;
    let slot_width = panel_width - pad * 2.0;

    for (index, kind) in preview.iter().enumerate() {
        let slot_y = slots_top + index as f32 * (slot_height + slot_gap);
        let border_alpha = if index == 0 { 0.55 } else { 0.26 };
        draw_rectangle(
            slot_x,
            slot_y,
            slot_width,
            slot_height,
            Color::new(0.012, 0.020, 0.040, 0.78),
        );
        draw_rectangle_lines(
            slot_x,
            slot_y,
            slot_width,
            slot_height,
            1.2,
            with_alpha(accent, border_alpha),
        );
        draw_piece_preview(
            *kind,
            slot_x + slot_width * 0.5,
            slot_y + slot_height * 0.5,
            15.0 * scale,
            1.0,
            &theme,
        );
        draw_text_right(
            &format!("{}", index + 1),
            slot_x + slot_width - 8.0 * scale,
            slot_y + 7.0 * scale,
            11.0 * scale,
            with_alpha(muted, 0.65),
        );
    }
}

fn draw_controls_footer(width: f32, height: f32, scale: f32, theme: &Theme, i18n: &I18n) {
    let hint = i18n.text("controls_footer");
    let size = 13.0 * scale;
    let text_w = text_width(&hint, size);
    let box_w = (text_w + 36.0 * scale).min(width - 16.0 * scale);
    let box_h = 26.0 * scale;
    let x = (width - box_w) * 0.5;
    let y = height - box_h - 14.0 * scale;
    draw_rectangle(x, y, box_w, box_h, Color::new(0.015, 0.025, 0.045, 0.62));
    draw_rectangle_lines(
        x,
        y,
        box_w,
        box_h,
        1.0,
        with_alpha(theme.frame_accent, 0.28),
    );
    draw_text_centered(
        &hint,
        width * 0.5,
        y + (box_h - size) * 0.5 - 1.0 * scale,
        size,
        with_alpha(Color::new(0.82, 0.88, 0.95, 1.0), 0.82),
    );
}

fn draw_title(elapsed: f32, scale: f32, i18n: &I18n) {
    let width = screen_width();
    let height = screen_height();
    let theme = Theme::default();
    let accent = theme.frame_accent;
    let pulse = 0.85 + 0.15 * (elapsed * 1.8).sin();

    draw_rectangle(0.0, 0.0, width, height, Color::new(0.0, 0.01, 0.03, 0.42));
    let panel_width = 660.0 * scale;
    let panel_height = 390.0 * scale;
    let x = (width - panel_width) * 0.5;
    let y = (height - panel_height) * 0.5 - 10.0 * scale;
    let center_x = width * 0.5;
    draw_panel(
        x,
        y,
        panel_width,
        panel_height,
        Color::new(0.012, 0.020, 0.048, 0.88),
        with_alpha(accent, 0.65),
    );

    let white = Color::new(1.0, 1.0, 1.0, 1.0);
    let title_color = with_alpha(mix_color(white, accent, 0.20), pulse);
    let title_y = y + 34.0 * scale;
    draw_text_centered(
        &i18n.text("title"),
        center_x + 3.0 * scale,
        title_y + 4.0 * scale,
        76.0 * scale,
        with_alpha(accent, 0.28),
    );
    draw_text_centered(
        &i18n.text("title"),
        center_x,
        title_y,
        76.0 * scale,
        title_color,
    );
    draw_text_centered(
        &i18n.text("subtitle"),
        center_x,
        y + 132.0 * scale,
        17.0 * scale,
        with_alpha(Color::new(0.75, 0.86, 0.95, 1.0), 0.86),
    );

    let bar_width = panel_width * 0.42 * (0.85 + 0.15 * (elapsed * 1.8).sin());
    draw_rectangle(
        center_x - bar_width * 0.5,
        y + 164.0 * scale,
        bar_width,
        2.5 * scale,
        with_alpha(accent, 0.85),
    );

    let option_one_y = y + 198.0 * scale;
    let option_x = x + panel_width * 0.16;
    let option_w = panel_width * 0.68;
    draw_rectangle(
        option_x,
        option_one_y - 8.0 * scale,
        option_w,
        42.0 * scale,
        with_alpha(accent, 0.14),
    );
    draw_rectangle_lines(
        option_x,
        option_one_y - 8.0 * scale,
        option_w,
        42.0 * scale,
        1.5,
        with_alpha(accent, 0.75),
    );
    draw_text_centered(
        &i18n.text("start_campaign"),
        center_x,
        option_one_y + 2.0 * scale,
        23.0 * scale,
        Color::new(0.96, 0.98, 1.0, 1.0),
    );
    draw_text_centered(
        &i18n.text("level_select"),
        center_x,
        y + 258.0 * scale,
        20.0 * scale,
        with_alpha(mix_color(white, accent, 0.35), 0.88),
    );
    draw_text_centered(
        &i18n.format("language_toggle", &[("language", i18n.language_name())]),
        center_x,
        y + 300.0 * scale,
        16.0 * scale,
        with_alpha(mix_color(white, accent, 0.35), 0.88),
    );
    draw_text_centered(
        &i18n.text("classic_rules"),
        center_x,
        y + panel_height - 40.0 * scale,
        13.0 * scale,
        with_alpha(Color::new(0.72, 0.80, 0.90, 1.0), 0.65),
    );

    draw_text_centered(
        &i18n.text("title_controls"),
        center_x,
        height - 42.0 * scale,
        14.0 * scale,
        with_alpha(Color::new(0.78, 0.86, 0.95, 1.0), 0.65),
    );
}

fn draw_level_select(game: &Game, elapsed: f32, scale: f32, i18n: &I18n) {
    let width = screen_width();
    let height = screen_height();
    let selected_theme = Theme::for_level(game.selected_level());
    let accent = selected_theme.frame_accent;
    let pulse = 0.5 + 0.5 * (elapsed * 2.2).sin();

    draw_rectangle(0.0, 0.0, width, height, Color::new(0.0, 0.01, 0.03, 0.58));
    let panel_width = 780.0 * scale;
    let panel_height = 600.0 * scale;
    let x = (width - panel_width) * 0.5;
    let y = (height - panel_height) * 0.5;
    let center_x = width * 0.5;
    let muted = with_alpha(Color::new(0.72, 0.80, 0.90, 1.0), 0.75);

    draw_panel(
        x,
        y,
        panel_width,
        panel_height,
        Color::new(0.012, 0.020, 0.048, 0.90),
        with_alpha(accent, 0.65),
    );
    draw_text_centered(
        &i18n.text("select_level"),
        center_x,
        y + 24.0 * scale,
        40.0 * scale,
        mix_color(Color::new(0.96, 0.98, 1.0, 1.0), accent, 0.20),
    );
    let unlocked_label = i18n.format(
        "unlocked",
        &[
            ("current", format!("{:02}", game.unlocked_level())),
            ("total", format!("{:02}", LEVEL_COUNT)),
        ],
    );
    draw_text_centered(
        &unlocked_label,
        center_x,
        y + 74.0 * scale,
        13.0 * scale,
        muted,
    );

    let pad = 30.0 * scale;
    let col_gap = 16.0 * scale;
    let row_gap = 9.0 * scale;
    let card_width = (panel_width - pad * 2.0 - col_gap) * 0.5;
    let card_height = 66.0 * scale;
    let start_y = y + 102.0 * scale;

    for index in 0..LEVEL_COUNT as usize {
        let level = (index as u8) + 1;
        let column = index / 5;
        let row = index % 5;
        let card_x = x + pad + column as f32 * (card_width + col_gap);
        let card_y = start_y + row as f32 * (card_height + row_gap);
        let card_theme = Theme::for_level(level);
        let unlocked = level <= game.unlocked_level();
        let selected = level == game.selected_level();
        let card_accent = if unlocked {
            card_theme.frame_accent
        } else {
            Color::new(0.35, 0.40, 0.48, 1.0)
        };
        let fill = if selected {
            with_alpha(card_accent, 0.18 + 0.08 * pulse)
        } else {
            Color::new(0.030, 0.045, 0.075, 0.72)
        };
        draw_rectangle(card_x, card_y, card_width, card_height, fill);
        let border_width = if selected { 2.2 } else { 1.2 };
        let border_alpha = if selected {
            0.95
        } else if unlocked {
            0.32
        } else {
            0.14
        };
        draw_rectangle_lines(
            card_x,
            card_y,
            card_width,
            card_height,
            border_width,
            with_alpha(card_accent, border_alpha),
        );
        draw_rectangle(
            card_x,
            card_y,
            4.0 * scale,
            card_height,
            with_alpha(card_accent, if unlocked { 0.9 } else { 0.25 }),
        );

        let text_x = card_x + 16.0 * scale;
        let title_color = if !unlocked {
            with_alpha(Color::new(0.60, 0.66, 0.75, 1.0), 0.35)
        } else if selected {
            Color::new(0.97, 0.99, 1.0, 1.0)
        } else {
            with_alpha(Color::new(0.86, 0.92, 0.98, 1.0), 0.85)
        };
        let title = format!("{:02}  {}", level, i18n.level_name(level));
        draw_text_at(
            &title,
            text_x,
            card_y + 12.0 * scale,
            16.0 * scale,
            title_color,
        );

        let detail = if unlocked {
            match LevelSpec::for_level(level) {
                Some(spec) => i18n.format(
                    "level_detail",
                    &[
                        ("goal", spec.goal_lines.to_string()),
                        ("gravity", spec.gravity_ms.to_string()),
                    ],
                ),
                None => String::new(),
            }
        } else {
            i18n.text("locked")
        };
        let detail_color = if unlocked {
            with_alpha(card_accent, 0.88)
        } else {
            with_alpha(Color::new(0.60, 0.66, 0.75, 1.0), 0.32)
        };
        draw_text_at(
            &detail,
            text_x,
            card_y + 38.0 * scale,
            12.0 * scale,
            detail_color,
        );
    }

    let grid_bottom = start_y + 5.0 * card_height + 4.0 * row_gap;
    let detail_y = grid_bottom + 18.0 * scale;
    let selected_spec = LevelSpec::for_level(game.selected_level());
    if let Some(spec) = selected_spec {
        let detail = i18n.format(
            "selected_detail",
            &[
                ("level", format!("{:02}", spec.level)),
                ("goal", spec.goal_lines.to_string()),
                ("gravity", spec.gravity_ms.to_string()),
                ("soft_drop", spec.soft_drop_ms.to_string()),
            ],
        );
        draw_text_centered(
            &detail,
            center_x,
            detail_y,
            14.0 * scale,
            with_alpha(Color::new(0.80, 0.88, 0.96, 1.0), 0.85),
        );
    }

    let prompt_y = y + panel_height - 66.0 * scale;
    draw_rectangle(
        x + panel_width * 0.18,
        prompt_y - 8.0 * scale,
        panel_width * 0.64,
        36.0 * scale,
        with_alpha(accent, 0.12),
    );
    draw_text_centered(
        &i18n.text("level_select_prompt"),
        center_x,
        prompt_y,
        17.0 * scale,
        mix_color(Color::new(0.96, 0.98, 1.0, 1.0), accent, 0.25),
    );
}

fn draw_modal(game: &Game, elapsed: f32, scale: f32, theme: &Theme, i18n: &I18n) {
    let width = screen_width();
    let height = screen_height();
    let accent = theme.frame_accent;
    let white = Color::new(0.96, 0.98, 1.0, 1.0);
    let muted = with_alpha(Color::new(0.76, 0.84, 0.93, 1.0), 0.82);
    let pulse = 0.82 + 0.18 * (elapsed * 2.4).sin();

    draw_rectangle(0.0, 0.0, width, height, Color::new(0.0, 0.01, 0.03, 0.52));
    let panel_width = 580.0 * scale;
    let panel_height = 300.0 * scale;
    let x = (width - panel_width) * 0.5;
    let y = (height - panel_height) * 0.5;
    let center_x = width * 0.5;
    draw_panel(
        x,
        y,
        panel_width,
        panel_height,
        Color::new(0.012, 0.020, 0.048, 0.90),
        with_alpha(accent, 0.75),
    );

    let title_y = y + 28.0 * scale;
    let rule_y = y + 86.0 * scale;
    let rule_width = panel_width * 0.34 * pulse;
    draw_rectangle(
        center_x - rule_width * 0.5,
        rule_y,
        rule_width,
        2.0 * scale,
        with_alpha(accent, 0.80),
    );

    match game.phase() {
        GamePhase::Paused => {
            draw_text_centered(
                &i18n.text("paused"),
                center_x,
                title_y,
                42.0 * scale,
                mix_color(white, accent, 0.30),
            );
            let stats = i18n.format(
                "pause_stats",
                &[
                    ("score", format_score(game.score())),
                    ("level", format!("{:02}", game.level())),
                    ("lines", game.lines_total().to_string()),
                ],
            );
            draw_text_centered(&stats, center_x, y + 108.0 * scale, 16.0 * scale, muted);
            draw_text_centered(
                &i18n.text("resume"),
                center_x,
                y + 162.0 * scale,
                19.0 * scale,
                mix_color(white, accent, 0.25),
            );
            draw_text_centered(
                &i18n.text("restart_run"),
                center_x,
                y + 198.0 * scale,
                15.0 * scale,
                muted,
            );
            draw_text_centered(
                &i18n.format(
                    "level_name",
                    &[
                        ("level", format!("{:02}", game.level())),
                        ("name", i18n.level_name(game.level())),
                    ],
                ),
                center_x,
                y + panel_height - 40.0 * scale,
                12.0 * scale,
                with_alpha(accent, 0.72),
            );
        }
        GamePhase::LevelClear => {
            let title = if game.level() >= LEVEL_COUNT {
                i18n.text("final_level_clear")
            } else {
                i18n.format("level_clear", &[("level", format!("{:02}", game.level()))])
            };
            let title_size = if game.level() >= LEVEL_COUNT {
                34.0 * scale
            } else {
                40.0 * scale
            };
            draw_text_centered(
                &title,
                center_x,
                title_y,
                title_size,
                mix_color(white, accent, 0.30),
            );
            let stats = i18n.format(
                "level_clear_stats",
                &[
                    ("score", format_score(game.score())),
                    ("lines", game.lines_total().to_string()),
                ],
            );
            draw_text_centered(&stats, center_x, y + 104.0 * scale, 16.0 * scale, muted);
            draw_text_centered(
                &i18n.format(
                    "lines_cleared",
                    &[("count", game.lines_in_level().to_string())],
                ),
                center_x,
                y + 134.0 * scale,
                15.0 * scale,
                with_alpha(accent, 0.90),
            );
            let prompt = if game.level() >= LEVEL_COUNT {
                i18n.text("finish_campaign")
            } else {
                i18n.format(
                    "continue_level",
                    &[("next", format!("{:02}", game.level() + 1))],
                )
            };
            draw_text_centered(
                &prompt,
                center_x,
                y + 190.0 * scale,
                18.0 * scale,
                mix_color(white, accent, 0.25),
            );
            draw_text_centered(
                &i18n.format(
                    "level_name",
                    &[
                        ("level", format!("{:02}", game.level())),
                        ("name", i18n.level_name(game.level())),
                    ],
                ),
                center_x,
                y + panel_height - 42.0 * scale,
                12.0 * scale,
                with_alpha(accent, 0.72),
            );
        }
        GamePhase::GameOver => {
            let warning = mix_color(Color::new(0.98, 0.40, 0.38, 1.0), accent, 0.20);
            draw_text_centered(
                &i18n.text("game_over"),
                center_x,
                title_y,
                42.0 * scale,
                warning,
            );
            draw_text_centered(
                &i18n.format("score_only", &[("score", format_score(game.score()))]),
                center_x,
                y + 108.0 * scale,
                21.0 * scale,
                white,
            );
            draw_text_centered(
                &i18n.format(
                    "reached_level",
                    &[
                        ("level", format!("{:02}", game.level())),
                        ("name", i18n.level_name(game.level())),
                    ],
                ),
                center_x,
                y + 144.0 * scale,
                15.0 * scale,
                muted,
            );
            draw_text_centered(
                &i18n.format("total_lines", &[("lines", game.lines_total().to_string())]),
                center_x,
                y + 172.0 * scale,
                15.0 * scale,
                muted,
            );
            draw_text_centered(
                &i18n.text("try_again"),
                center_x,
                y + 218.0 * scale,
                19.0 * scale,
                mix_color(white, accent, 0.25),
            );
        }
        GamePhase::Victory => {
            let gold = mix_color(white, Color::new(1.0, 0.82, 0.35, 1.0), 0.45);
            draw_text_centered(&i18n.text("victory"), center_x, title_y, 44.0 * scale, gold);
            draw_text_centered(
                &i18n.text("all_levels_cleared"),
                center_x,
                y + 104.0 * scale,
                19.0 * scale,
                with_alpha(accent, 0.95),
            );
            draw_text_centered(
                &i18n.format("final_score", &[("score", format_score(game.score()))]),
                center_x,
                y + 142.0 * scale,
                22.0 * scale,
                white,
            );
            draw_text_centered(
                &i18n.format("total_lines", &[("lines", game.lines_total().to_string())]),
                center_x,
                y + 176.0 * scale,
                15.0 * scale,
                muted,
            );
            draw_text_centered(
                &i18n.text("play_again"),
                center_x,
                y + 220.0 * scale,
                19.0 * scale,
                mix_color(white, accent, 0.25),
            );
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::{format_score, goal_progress, preview_cells};
    use crate::rules::TetrominoKind;
    use std::collections::BTreeSet;

    #[test]
    fn preview_cells_are_four_normalized_unique_cells() {
        for kind in TetrominoKind::ALL {
            let cells = preview_cells(kind);
            assert_eq!(cells.len(), 4);
            let set: BTreeSet<(i32, i32)> = cells.iter().copied().collect();
            assert_eq!(set.len(), 4);
            assert_eq!(cells.iter().map(|cell| cell.0).min(), Some(0));
            assert_eq!(cells.iter().map(|cell| cell.1).min(), Some(0));
            let max_x = cells.iter().map(|cell| cell.0).max().unwrap_or(0);
            let max_y = cells.iter().map(|cell| cell.1).max().unwrap_or(0);
            assert!(max_x <= 3);
            assert!(max_y <= 2);
            let sorted = {
                let mut copy = cells.clone();
                copy.sort_by_key(|cell| (cell.1, cell.0));
                copy
            };
            assert_eq!(cells, sorted);
        }
    }

    #[test]
    fn format_score_pads_to_seven_digits() {
        assert_eq!(format_score(0), "0000000");
        assert_eq!(format_score(42), "0000042");
        assert_eq!(format_score(1_234_567), "1234567");
        assert_eq!(format_score(12_345_678), "12345678");
    }

    #[test]
    fn goal_progress_clamps_to_unit_range() {
        assert_eq!(goal_progress(0, 10), 0.0);
        assert_eq!(goal_progress(5, 10), 0.5);
        assert_eq!(goal_progress(10, 10), 1.0);
        assert_eq!(goal_progress(25, 10), 1.0);
        assert_eq!(goal_progress(5, 0), 0.0);
    }
}
