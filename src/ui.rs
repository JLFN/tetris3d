//! Screen-space presentation for the portable desktop client.
//!
//! The UI draws into the same owned canvas as the 3D scene. It reads immutable
//! game state and the selected JSON catalog without advancing gameplay.

use crate::game::{Game, GamePhase, LEVEL_COUNT, LevelSpec};
use crate::graphics::{Canvas, Color, text_width as bitmap_text_width};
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
pub fn draw(canvas: &mut Canvas, game: &Game, elapsed: f32, i18n: &I18n) {
    let mut ui = Ui::new(canvas);
    match game.phase() {
        GamePhase::Title => ui.title(elapsed, i18n),
        GamePhase::LevelSelect => ui.level_select(game, elapsed, i18n),
        GamePhase::Playing => {
            let theme = Theme::for_level(game.level());
            ui.hud(game, &theme, i18n);
        }
        GamePhase::Paused | GamePhase::LevelClear | GamePhase::GameOver | GamePhase::Victory => {
            let theme = Theme::for_level(game.level());
            ui.hud(game, &theme, i18n);
            ui.modal(game, elapsed, &theme, i18n);
        }
    }
}

struct Ui<'a> {
    canvas: &'a mut Canvas,
    scale: f32,
}

impl<'a> Ui<'a> {
    fn new(canvas: &'a mut Canvas) -> Self {
        let scale = (canvas.width() as f32 / 1280.0)
            .min(canvas.height().max(1) as f32 / 900.0)
            .clamp(0.7, 1.6);
        Self { canvas, scale }
    }

    fn text(&mut self, text: &str, x: f32, y: f32, size: f32, color: Color) {
        self.canvas.text(text, x, y, size, color);
    }

    fn centered(&mut self, text: &str, center_x: f32, y: f32, size: f32, color: Color) {
        let width = bitmap_text_width(text, size);
        self.text(text, center_x - width * 0.5, y, size, color);
    }

    fn right(&mut self, text: &str, right_x: f32, y: f32, size: f32, color: Color) {
        let width = bitmap_text_width(text, size);
        self.text(text, right_x - width, y, size, color);
    }

    fn panel(&mut self, x: f32, y: f32, width: f32, height: f32, fill: Color, border: Color) {
        self.canvas.fill_rect(
            x + 4.0,
            y + 5.0,
            width,
            height,
            Color::new(0.0, 0.0, 0.0, 0.28),
        );
        self.canvas.fill_rect(x, y, width, height, fill);
        self.canvas.stroke_rect(x, y, width, height, 1.5, border);
        self.canvas
            .fill_rect(x, y, width, 2.5, with_alpha(border, border.a.min(0.9)));
    }

    fn preview(
        &mut self,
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
            self.canvas
                .fill_rect(px, py, size, size, with_alpha(shade(base, 0.82), alpha));
            self.canvas.fill_rect(
                px + inset,
                py + inset,
                size - inset * 2.0,
                size - inset * 2.0,
                with_alpha(mix_color(base, white, 0.18), alpha),
            );
            self.canvas.fill_rect(
                px + inset,
                py + inset,
                size - inset * 2.0,
                highlight_height,
                with_alpha(white, alpha * 0.30),
            );
        }
    }

    fn hud(&mut self, game: &Game, theme: &Theme, i18n: &I18n) {
        let scale = self.scale;
        let width = self.canvas.width() as f32;
        let height = self.canvas.height() as f32;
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
        self.panel(left_x, top, panel_width, score_height, panel_fill, border);
        self.score_panel(game, left_x, top, panel_width, theme, i18n);

        let level_y = top + score_height + gap;
        let level_height = 92.0 * scale;
        self.panel(
            left_x,
            level_y,
            panel_width,
            level_height,
            panel_fill,
            border,
        );
        self.level_panel(game, left_x, level_y, panel_width, theme, i18n);

        let lines_y = level_y + level_height + gap;
        let lines_height = 104.0 * scale;
        self.panel(
            left_x,
            lines_y,
            panel_width,
            lines_height,
            panel_fill,
            border,
        );
        self.lines_panel(game, left_x, lines_y, panel_width, theme, i18n);

        let hold_y = lines_y + lines_height + gap;
        let hold_height = 130.0 * scale;
        self.panel(left_x, hold_y, panel_width, hold_height, panel_fill, border);
        self.hold_panel(game, left_x, hold_y, panel_width, hold_height, i18n);

        let next_height = 300.0 * scale;
        self.panel(right_x, top, panel_width, next_height, panel_fill, border);
        self.next_panel(game, right_x, top, panel_width, next_height, i18n);
        self.footer(width, height, theme, i18n);
    }

    fn score_panel(
        &mut self,
        game: &Game,
        x: f32,
        y: f32,
        panel_width: f32,
        theme: &Theme,
        i18n: &I18n,
    ) {
        let scale = self.scale;
        let pad = 14.0 * scale;
        let muted = with_alpha(Color::new(0.72, 0.80, 0.90, 1.0), 0.75);
        let bright = mix_color(Color::new(0.95, 0.98, 1.0, 1.0), theme.frame_accent, 0.12);
        self.text(&i18n.text("score"), x + pad, y + pad, 13.0 * scale, muted);
        self.text(
            &format_score(game.score()),
            x + pad,
            y + pad + 20.0 * scale,
            31.0 * scale,
            bright,
        );
        self.right(
            &i18n.text("points"),
            x + panel_width - pad,
            y + pad + 32.0 * scale,
            11.0 * scale,
            muted,
        );
    }

    fn level_panel(
        &mut self,
        game: &Game,
        x: f32,
        y: f32,
        panel_width: f32,
        theme: &Theme,
        i18n: &I18n,
    ) {
        let scale = self.scale;
        let pad = 14.0 * scale;
        let muted = with_alpha(Color::new(0.72, 0.80, 0.90, 1.0), 0.75);
        let bright = mix_color(Color::new(0.95, 0.98, 1.0, 1.0), theme.frame_accent, 0.20);
        self.text(&i18n.text("level"), x + pad, y + pad, 13.0 * scale, muted);
        self.text(
            &format!("{:02} / {:02}", game.level(), LEVEL_COUNT),
            x + pad,
            y + pad + 19.0 * scale,
            27.0 * scale,
            bright,
        );
        self.text(
            &i18n.level_name(game.level()),
            x + pad,
            y + pad + 54.0 * scale,
            11.0 * scale,
            with_alpha(theme.frame_accent, 0.90),
        );
        self.right(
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

    fn lines_panel(
        &mut self,
        game: &Game,
        x: f32,
        y: f32,
        panel_width: f32,
        theme: &Theme,
        i18n: &I18n,
    ) {
        let scale = self.scale;
        let pad = 14.0 * scale;
        let muted = with_alpha(Color::new(0.72, 0.80, 0.90, 1.0), 0.75);
        let bright = mix_color(Color::new(0.95, 0.98, 1.0, 1.0), theme.frame_accent, 0.10);
        let accent = theme.frame_accent;
        let goal = game.lines_goal();
        let progress = goal_progress(game.lines_in_level(), goal);

        self.text(&i18n.text("lines"), x + pad, y + pad, 13.0 * scale, muted);
        self.text(
            &format!("{:03}", game.lines_total()),
            x + pad,
            y + pad + 18.0 * scale,
            29.0 * scale,
            bright,
        );
        let goal_label_y = y + 64.0 * scale;
        self.text(
            &i18n.text("goal"),
            x + pad,
            goal_label_y,
            11.0 * scale,
            muted,
        );
        self.right(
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
        self.canvas.fill_rect(
            bar_x,
            bar_y,
            bar_width,
            bar_height,
            with_alpha(Color::new(1.0, 1.0, 1.0, 1.0), 0.12),
        );
        if progress > 0.0 {
            self.canvas.fill_rect(
                bar_x,
                bar_y,
                bar_width * progress,
                bar_height,
                with_alpha(accent, 0.95),
            );
        }
        self.canvas.stroke_rect(
            bar_x,
            bar_y,
            bar_width,
            bar_height,
            1.0,
            with_alpha(accent, 0.55),
        );
    }

    fn hold_panel(
        &mut self,
        game: &Game,
        x: f32,
        y: f32,
        panel_width: f32,
        panel_height: f32,
        i18n: &I18n,
    ) {
        let scale = self.scale;
        let theme = Theme::for_level(game.level());
        let pad = 14.0 * scale;
        let muted = with_alpha(Color::new(0.72, 0.80, 0.90, 1.0), 0.75);
        let accent = theme.frame_accent;
        let slot_ready = game.can_hold();
        self.text(&i18n.text("hold"), x + pad, y + pad, 13.0 * scale, muted);
        if !slot_ready {
            self.right(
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
        self.canvas.fill_rect(
            slot_x,
            slot_y,
            slot_width,
            slot_height,
            Color::new(0.012, 0.020, 0.040, 0.78),
        );
        self.canvas
            .stroke_rect(slot_x, slot_y, slot_width, slot_height, 1.2, slot_border);

        match game.held_piece() {
            Some(kind) => {
                let alpha = if slot_ready { 1.0 } else { 0.38 };
                self.preview(
                    kind,
                    slot_x + slot_width * 0.5,
                    slot_y + slot_height * 0.5,
                    16.0 * scale,
                    alpha,
                    &theme,
                );
            }
            None => self.centered(
                &i18n.text("empty"),
                slot_x + slot_width * 0.5,
                slot_y + slot_height * 0.5 - 7.0 * scale,
                13.0 * scale,
                with_alpha(muted, 0.55),
            ),
        }
    }

    fn next_panel(
        &mut self,
        game: &Game,
        x: f32,
        y: f32,
        panel_width: f32,
        panel_height: f32,
        i18n: &I18n,
    ) {
        let scale = self.scale;
        let theme = Theme::for_level(game.level());
        let pad = 14.0 * scale;
        let muted = with_alpha(Color::new(0.72, 0.80, 0.90, 1.0), 0.75);
        let accent = theme.frame_accent;
        self.text(&i18n.text("next"), x + pad, y + pad, 13.0 * scale, muted);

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
            self.canvas.fill_rect(
                slot_x,
                slot_y,
                slot_width,
                slot_height,
                Color::new(0.012, 0.020, 0.040, 0.78),
            );
            self.canvas.stroke_rect(
                slot_x,
                slot_y,
                slot_width,
                slot_height,
                1.2,
                with_alpha(accent, border_alpha),
            );
            self.preview(
                *kind,
                slot_x + slot_width * 0.5,
                slot_y + slot_height * 0.5,
                15.0 * scale,
                1.0,
                &theme,
            );
            self.right(
                &format!("{}", index + 1),
                slot_x + slot_width - 8.0 * scale,
                slot_y + 7.0 * scale,
                11.0 * scale,
                with_alpha(muted, 0.65),
            );
        }
    }

    fn footer(&mut self, width: f32, height: f32, theme: &Theme, i18n: &I18n) {
        let scale = self.scale;
        let hint = i18n.text("controls_footer");
        let size = 13.0 * scale;
        let text_w = bitmap_text_width(&hint, size);
        let box_w = (text_w + 36.0 * scale).min((width - 16.0 * scale).max(1.0));
        let box_h = 26.0 * scale;
        let x = (width - box_w) * 0.5;
        let y = height - box_h - 14.0 * scale;
        self.canvas
            .fill_rect(x, y, box_w, box_h, Color::new(0.015, 0.025, 0.045, 0.62));
        self.canvas.stroke_rect(
            x,
            y,
            box_w,
            box_h,
            1.0,
            with_alpha(theme.frame_accent, 0.28),
        );
        self.centered(
            &hint,
            width * 0.5,
            y + (box_h - size) * 0.5 - 1.0 * scale,
            size,
            with_alpha(Color::new(0.82, 0.88, 0.95, 1.0), 0.82),
        );
    }

    fn title(&mut self, elapsed: f32, i18n: &I18n) {
        let scale = self.scale;
        let width = self.canvas.width() as f32;
        let height = self.canvas.height() as f32;
        let theme = Theme::default();
        let accent = theme.frame_accent;
        let pulse = 0.85 + 0.15 * (elapsed * 1.8).sin();

        self.canvas
            .fill_rect(0.0, 0.0, width, height, Color::new(0.0, 0.01, 0.03, 0.42));
        let panel_width = 660.0 * scale;
        let panel_height = 390.0 * scale;
        let x = (width - panel_width) * 0.5;
        let y = (height - panel_height) * 0.5 - 10.0 * scale;
        let center_x = width * 0.5;
        self.panel(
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
        self.centered(
            &i18n.text("title"),
            center_x + 3.0 * scale,
            title_y + 4.0 * scale,
            76.0 * scale,
            with_alpha(accent, 0.28),
        );
        self.centered(
            &i18n.text("title"),
            center_x,
            title_y,
            76.0 * scale,
            title_color,
        );
        self.centered(
            &i18n.text("subtitle"),
            center_x,
            y + 132.0 * scale,
            17.0 * scale,
            with_alpha(Color::new(0.75, 0.86, 0.95, 1.0), 0.86),
        );

        let bar_width = panel_width * 0.42 * (0.85 + 0.15 * (elapsed * 1.8).sin());
        self.canvas.fill_rect(
            center_x - bar_width * 0.5,
            y + 164.0 * scale,
            bar_width,
            2.5 * scale,
            with_alpha(accent, 0.85),
        );

        let option_one_y = y + 198.0 * scale;
        let option_x = x + panel_width * 0.16;
        let option_w = panel_width * 0.68;
        self.canvas.fill_rect(
            option_x,
            option_one_y - 8.0 * scale,
            option_w,
            42.0 * scale,
            with_alpha(accent, 0.14),
        );
        self.canvas.stroke_rect(
            option_x,
            option_one_y - 8.0 * scale,
            option_w,
            42.0 * scale,
            1.5,
            with_alpha(accent, 0.75),
        );
        self.centered(
            &i18n.text("start_campaign"),
            center_x,
            option_one_y + 2.0 * scale,
            23.0 * scale,
            Color::new(0.96, 0.98, 1.0, 1.0),
        );
        self.centered(
            &i18n.text("level_select"),
            center_x,
            y + 258.0 * scale,
            20.0 * scale,
            with_alpha(mix_color(white, accent, 0.35), 0.88),
        );
        self.centered(
            &i18n.format("language_toggle", &[("language", i18n.language_name())]),
            center_x,
            y + 300.0 * scale,
            16.0 * scale,
            with_alpha(mix_color(white, accent, 0.35), 0.88),
        );
        self.centered(
            &i18n.text("classic_rules"),
            center_x,
            y + panel_height - 40.0 * scale,
            13.0 * scale,
            with_alpha(Color::new(0.72, 0.80, 0.90, 1.0), 0.65),
        );
        self.centered(
            &i18n.text("title_controls"),
            center_x,
            height - 42.0 * scale,
            14.0 * scale,
            with_alpha(Color::new(0.78, 0.86, 0.95, 1.0), 0.65),
        );
    }

    fn level_select(&mut self, game: &Game, elapsed: f32, i18n: &I18n) {
        let scale = self.scale;
        let width = self.canvas.width() as f32;
        let height = self.canvas.height() as f32;
        let selected_theme = Theme::for_level(game.selected_level());
        let accent = selected_theme.frame_accent;
        let pulse = 0.5 + 0.5 * (elapsed * 2.2).sin();

        self.canvas
            .fill_rect(0.0, 0.0, width, height, Color::new(0.0, 0.01, 0.03, 0.58));
        let panel_width = 780.0 * scale;
        let panel_height = 600.0 * scale;
        let x = (width - panel_width) * 0.5;
        let y = (height - panel_height) * 0.5;
        let center_x = width * 0.5;
        let muted = with_alpha(Color::new(0.72, 0.80, 0.90, 1.0), 0.75);

        self.panel(
            x,
            y,
            panel_width,
            panel_height,
            Color::new(0.012, 0.020, 0.048, 0.90),
            with_alpha(accent, 0.65),
        );
        self.centered(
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
        self.centered(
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
            self.canvas
                .fill_rect(card_x, card_y, card_width, card_height, fill);
            let border_width = if selected { 2.2 } else { 1.2 };
            let border_alpha = if selected {
                0.95
            } else if unlocked {
                0.32
            } else {
                0.14
            };
            self.canvas.stroke_rect(
                card_x,
                card_y,
                card_width,
                card_height,
                border_width,
                with_alpha(card_accent, border_alpha),
            );
            self.canvas.fill_rect(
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
            self.text(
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
            self.text(
                &detail,
                text_x,
                card_y + 38.0 * scale,
                12.0 * scale,
                detail_color,
            );
        }

        let grid_bottom = start_y + 5.0 * card_height + 4.0 * row_gap;
        let detail_y = grid_bottom + 18.0 * scale;
        if let Some(spec) = LevelSpec::for_level(game.selected_level()) {
            let detail = i18n.format(
                "selected_detail",
                &[
                    ("level", format!("{:02}", spec.level)),
                    ("goal", spec.goal_lines.to_string()),
                    ("gravity", spec.gravity_ms.to_string()),
                    ("soft_drop", spec.soft_drop_ms.to_string()),
                ],
            );
            self.centered(
                &detail,
                center_x,
                detail_y,
                14.0 * scale,
                with_alpha(Color::new(0.80, 0.88, 0.96, 1.0), 0.85),
            );
        }

        let prompt_y = y + panel_height - 66.0 * scale;
        self.canvas.fill_rect(
            x + panel_width * 0.18,
            prompt_y - 8.0 * scale,
            panel_width * 0.64,
            36.0 * scale,
            with_alpha(accent, 0.12),
        );
        self.centered(
            &i18n.text("level_select_prompt"),
            center_x,
            prompt_y,
            17.0 * scale,
            mix_color(Color::new(0.96, 0.98, 1.0, 1.0), accent, 0.25),
        );
    }

    fn modal(&mut self, game: &Game, elapsed: f32, theme: &Theme, i18n: &I18n) {
        let scale = self.scale;
        let width = self.canvas.width() as f32;
        let height = self.canvas.height() as f32;
        let accent = theme.frame_accent;
        let white = Color::new(0.96, 0.98, 1.0, 1.0);
        let muted = with_alpha(Color::new(0.76, 0.84, 0.93, 1.0), 0.82);
        let pulse = 0.82 + 0.18 * (elapsed * 2.4).sin();

        self.canvas
            .fill_rect(0.0, 0.0, width, height, Color::new(0.0, 0.01, 0.03, 0.52));
        let panel_width = 580.0 * scale;
        let panel_height = 300.0 * scale;
        let x = (width - panel_width) * 0.5;
        let y = (height - panel_height) * 0.5;
        let center_x = width * 0.5;
        self.panel(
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
        self.canvas.fill_rect(
            center_x - rule_width * 0.5,
            rule_y,
            rule_width,
            2.0 * scale,
            with_alpha(accent, 0.80),
        );

        match game.phase() {
            GamePhase::Paused => {
                self.centered(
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
                self.centered(&stats, center_x, y + 108.0 * scale, 16.0 * scale, muted);
                self.centered(
                    &i18n.text("resume"),
                    center_x,
                    y + 162.0 * scale,
                    19.0 * scale,
                    mix_color(white, accent, 0.25),
                );
                self.centered(
                    &i18n.text("restart_run"),
                    center_x,
                    y + 198.0 * scale,
                    15.0 * scale,
                    muted,
                );
                self.centered(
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
                self.centered(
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
                self.centered(&stats, center_x, y + 104.0 * scale, 16.0 * scale, muted);
                self.centered(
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
                self.centered(
                    &prompt,
                    center_x,
                    y + 190.0 * scale,
                    18.0 * scale,
                    mix_color(white, accent, 0.25),
                );
                self.centered(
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
                self.centered(
                    &i18n.text("game_over"),
                    center_x,
                    title_y,
                    42.0 * scale,
                    warning,
                );
                self.centered(
                    &i18n.format("score_only", &[("score", format_score(game.score()))]),
                    center_x,
                    y + 108.0 * scale,
                    21.0 * scale,
                    white,
                );
                self.centered(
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
                self.centered(
                    &i18n.format("total_lines", &[("lines", game.lines_total().to_string())]),
                    center_x,
                    y + 172.0 * scale,
                    15.0 * scale,
                    muted,
                );
                self.centered(
                    &i18n.text("try_again"),
                    center_x,
                    y + 218.0 * scale,
                    19.0 * scale,
                    mix_color(white, accent, 0.25),
                );
            }
            GamePhase::Victory => {
                let gold = mix_color(white, Color::new(1.0, 0.82, 0.35, 1.0), 0.45);
                self.centered(&i18n.text("victory"), center_x, title_y, 44.0 * scale, gold);
                self.centered(
                    &i18n.text("all_levels_cleared"),
                    center_x,
                    y + 104.0 * scale,
                    19.0 * scale,
                    with_alpha(accent, 0.95),
                );
                self.centered(
                    &i18n.format("final_score", &[("score", format_score(game.score()))]),
                    center_x,
                    y + 142.0 * scale,
                    22.0 * scale,
                    white,
                );
                self.centered(
                    &i18n.format("total_lines", &[("lines", game.lines_total().to_string())]),
                    center_x,
                    y + 176.0 * scale,
                    15.0 * scale,
                    muted,
                );
                self.centered(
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
}

#[cfg(test)]
mod tests {
    use super::{draw, format_score, goal_progress, preview_cells};
    use crate::Game;
    use crate::graphics::Canvas;
    use crate::i18n::I18n;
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

    #[test]
    fn canvas_draw_covers_title_select_play_and_pause() {
        let mut canvas = Canvas::new(320, 240);
        let mut game = Game::new(7);
        let i18n = I18n::new();

        draw(&mut canvas, &game, 0.0, &i18n);
        assert!(game.open_level_select());
        draw(&mut canvas, &game, 0.1, &i18n);
        assert!(game.confirm_level_select());
        draw(&mut canvas, &game, 0.2, &i18n);
        assert!(game.toggle_pause());
        draw(&mut canvas, &game, 0.3, &i18n);
        assert!(canvas.pixels().iter().any(|pixel| *pixel != 0));
    }
}
