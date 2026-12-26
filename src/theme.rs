//! Central color palette and lighting parameters for the 3D presentation.
//!
//! The rules engine never reads this module. Renderers select a [`Theme`],
//! derive per-face shading with the light intensities stored here, and draw
//! the scene using the crate's graphics colors. Level names are localization keys
//! resolved by the JSON-backed [`crate::i18n::I18n`] module.

use crate::graphics::Color;

use crate::game::LEVEL_COUNT;
use crate::rules::TetrominoKind;

/// Complete visual palette and lighting configuration for one scene.
///
/// [`Theme::default`] supplies the deep midnight arcade palette for level one.
/// [`Theme::for_level`] derives ten distinct palettes that keep the same
/// shading contract while changing backdrop, frame, haze, well, and pedestal
/// colors for each campaign level.
#[derive(Clone, Debug)]
pub struct Theme {
    /// Color at the top of the depth backdrop gradient.
    pub backdrop_top: Color,
    /// Color at the bottom of the depth backdrop gradient.
    pub backdrop_bottom: Color,
    /// Haze color layered behind the well; its alpha is set per use.
    pub backdrop_haze: Color,
    /// Color of the horizontal floor plane under the pedestal.
    pub floor: Color,
    /// Base color of distant architectural side columns.
    pub architecture_dark: Color,
    /// Accent color of thin light strips on the distant columns.
    pub architecture_edge: Color,
    /// Top color of the vertical gradient inside the well.
    pub well_back_top: Color,
    /// Bottom color of the vertical gradient inside the well.
    pub well_back_bottom: Color,
    /// Color of the lines dividing the ten-by-twenty well into cells.
    pub grid_line: Color,
    /// Darkest frame material used around the well.
    pub frame_dark: Color,
    /// Mid-tone frame material used for the well pillars and sill.
    pub frame_mid: Color,
    /// Lightest frame material used for caps and highlights.
    pub frame_light: Color,
    /// Glowing accent color on the frame trim.
    pub frame_accent: Color,
    /// Darkest material of the stepped floor pedestal.
    pub pedestal_dark: Color,
    /// Mid-tone material of the stepped floor pedestal.
    pub pedestal_mid: Color,
    /// Light top surface material of the floor pedestal.
    pub pedestal_top: Color,
    /// Glowing trim color on the pedestal edges.
    pub pedestal_trim: Color,
    /// Opacity of translucent ghost cubes.
    pub ghost_alpha: f32,
    /// Opacity of the wireframe outline around ghost cubes.
    pub ghost_edge_alpha: f32,
    /// Fraction of white mixed into bevel highlights.
    pub highlight_mix: f32,
    /// Multiplier applied to face colors for bevel shadows.
    pub shadow_scale: f32,
    /// Ambient light fraction applied to every cube face.
    pub ambient: f32,
    /// Contribution of the key light to faces facing it.
    pub key_strength: f32,
    /// Contribution of the fill light to faces facing it.
    pub fill_strength: f32,
    /// Base colors for the seven tetromino kinds in standard order.
    pub piece_colors: [Color; 7],
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            backdrop_top: Color::new(0.010, 0.016, 0.045, 1.0),
            backdrop_bottom: Color::new(0.030, 0.055, 0.110, 1.0),
            backdrop_haze: Color::new(0.10, 0.42, 0.62, 1.0),
            floor: Color::new(0.018, 0.028, 0.055, 1.0),
            architecture_dark: Color::new(0.028, 0.045, 0.085, 1.0),
            architecture_edge: Color::new(0.14, 0.48, 0.66, 1.0),
            well_back_top: Color::new(0.018, 0.035, 0.075, 1.0),
            well_back_bottom: Color::new(0.010, 0.018, 0.042, 1.0),
            grid_line: Color::new(0.18, 0.36, 0.46, 0.55),
            frame_dark: Color::new(0.045, 0.075, 0.125, 1.0),
            frame_mid: Color::new(0.10, 0.17, 0.26, 1.0),
            frame_light: Color::new(0.22, 0.34, 0.46, 1.0),
            frame_accent: Color::new(0.22, 0.80, 0.94, 1.0),
            pedestal_dark: Color::new(0.028, 0.042, 0.075, 1.0),
            pedestal_mid: Color::new(0.075, 0.11, 0.17, 1.0),
            pedestal_top: Color::new(0.12, 0.18, 0.26, 1.0),
            pedestal_trim: Color::new(0.22, 0.72, 0.86, 1.0),
            ghost_alpha: 0.16,
            ghost_edge_alpha: 0.82,
            highlight_mix: 0.30,
            shadow_scale: 0.68,
            ambient: 0.46,
            key_strength: 0.56,
            fill_strength: 0.20,
            piece_colors: [
                Color::new(0.16, 0.84, 0.94, 1.0),
                Color::new(0.98, 0.80, 0.22, 1.0),
                Color::new(0.70, 0.40, 0.95, 1.0),
                Color::new(0.36, 0.88, 0.46, 1.0),
                Color::new(0.95, 0.32, 0.36, 1.0),
                Color::new(0.26, 0.50, 0.98, 1.0),
                Color::new(0.99, 0.56, 0.18, 1.0),
            ],
        }
    }
}

/// Core colors that define one campaign level palette.
#[derive(Clone, Copy)]
struct LevelPalette {
    name_key: &'static str,
    accent: Color,
    backdrop_top: Color,
    backdrop_bottom: Color,
    haze: Color,
    floor: Color,
    well_top: Color,
    well_bottom: Color,
}

/// Ten curated campaign palettes in ascending level order.
const LEVEL_PALETTES: [LevelPalette; LEVEL_COUNT as usize] = [
    LevelPalette {
        name_key: "level.1",
        accent: Color::new(0.22, 0.80, 0.94, 1.0),
        backdrop_top: Color::new(0.010, 0.016, 0.045, 1.0),
        backdrop_bottom: Color::new(0.030, 0.055, 0.110, 1.0),
        haze: Color::new(0.10, 0.42, 0.62, 1.0),
        floor: Color::new(0.018, 0.028, 0.055, 1.0),
        well_top: Color::new(0.018, 0.035, 0.075, 1.0),
        well_bottom: Color::new(0.010, 0.018, 0.042, 1.0),
    },
    LevelPalette {
        name_key: "level.2",
        accent: Color::new(0.98, 0.28, 0.72, 1.0),
        backdrop_top: Color::new(0.030, 0.008, 0.050, 1.0),
        backdrop_bottom: Color::new(0.095, 0.025, 0.145, 1.0),
        haze: Color::new(0.62, 0.14, 0.52, 1.0),
        floor: Color::new(0.035, 0.010, 0.055, 1.0),
        well_top: Color::new(0.060, 0.020, 0.090, 1.0),
        well_bottom: Color::new(0.025, 0.008, 0.045, 1.0),
    },
    LevelPalette {
        name_key: "level.3",
        accent: Color::new(1.00, 0.48, 0.14, 1.0),
        backdrop_top: Color::new(0.040, 0.016, 0.008, 1.0),
        backdrop_bottom: Color::new(0.125, 0.045, 0.020, 1.0),
        haze: Color::new(0.75, 0.26, 0.08, 1.0),
        floor: Color::new(0.045, 0.018, 0.010, 1.0),
        well_top: Color::new(0.080, 0.030, 0.014, 1.0),
        well_bottom: Color::new(0.035, 0.012, 0.006, 1.0),
    },
    LevelPalette {
        name_key: "level.4",
        accent: Color::new(0.24, 0.95, 0.52, 1.0),
        backdrop_top: Color::new(0.008, 0.035, 0.026, 1.0),
        backdrop_bottom: Color::new(0.020, 0.105, 0.070, 1.0),
        haze: Color::new(0.10, 0.58, 0.34, 1.0),
        floor: Color::new(0.010, 0.040, 0.030, 1.0),
        well_top: Color::new(0.015, 0.070, 0.050, 1.0),
        well_bottom: Color::new(0.006, 0.028, 0.020, 1.0),
    },
    LevelPalette {
        name_key: "level.5",
        accent: Color::new(1.00, 0.82, 0.22, 1.0),
        backdrop_top: Color::new(0.045, 0.030, 0.008, 1.0),
        backdrop_bottom: Color::new(0.140, 0.085, 0.020, 1.0),
        haze: Color::new(0.82, 0.55, 0.10, 1.0),
        floor: Color::new(0.050, 0.035, 0.010, 1.0),
        well_top: Color::new(0.085, 0.055, 0.015, 1.0),
        well_bottom: Color::new(0.030, 0.020, 0.006, 1.0),
    },
    LevelPalette {
        name_key: "level.6",
        accent: Color::new(0.64, 0.36, 1.00, 1.0),
        backdrop_top: Color::new(0.020, 0.010, 0.055, 1.0),
        backdrop_bottom: Color::new(0.065, 0.030, 0.150, 1.0),
        haze: Color::new(0.42, 0.20, 0.82, 1.0),
        floor: Color::new(0.025, 0.012, 0.060, 1.0),
        well_top: Color::new(0.040, 0.020, 0.095, 1.0),
        well_bottom: Color::new(0.015, 0.008, 0.040, 1.0),
    },
    LevelPalette {
        name_key: "level.7",
        accent: Color::new(0.62, 0.92, 1.00, 1.0),
        backdrop_top: Color::new(0.020, 0.040, 0.060, 1.0),
        backdrop_bottom: Color::new(0.060, 0.115, 0.155, 1.0),
        haze: Color::new(0.42, 0.72, 0.86, 1.0),
        floor: Color::new(0.028, 0.050, 0.070, 1.0),
        well_top: Color::new(0.035, 0.070, 0.100, 1.0),
        well_bottom: Color::new(0.015, 0.030, 0.050, 1.0),
    },
    LevelPalette {
        name_key: "level.8",
        accent: Color::new(1.00, 0.20, 0.24, 1.0),
        backdrop_top: Color::new(0.050, 0.008, 0.014, 1.0),
        backdrop_bottom: Color::new(0.140, 0.022, 0.035, 1.0),
        haze: Color::new(0.72, 0.10, 0.16, 1.0),
        floor: Color::new(0.055, 0.010, 0.016, 1.0),
        well_top: Color::new(0.085, 0.014, 0.022, 1.0),
        well_bottom: Color::new(0.032, 0.006, 0.010, 1.0),
    },
    LevelPalette {
        name_key: "level.9",
        accent: Color::new(0.96, 0.66, 0.20, 1.0),
        backdrop_top: Color::new(0.012, 0.016, 0.050, 1.0),
        backdrop_bottom: Color::new(0.050, 0.040, 0.085, 1.0),
        haze: Color::new(0.55, 0.38, 0.12, 1.0),
        floor: Color::new(0.020, 0.020, 0.045, 1.0),
        well_top: Color::new(0.030, 0.030, 0.075, 1.0),
        well_bottom: Color::new(0.012, 0.012, 0.035, 1.0),
    },
    LevelPalette {
        name_key: "level.10",
        accent: Color::new(1.00, 0.94, 1.00, 1.0),
        backdrop_top: Color::new(0.020, 0.010, 0.040, 1.0),
        backdrop_bottom: Color::new(0.065, 0.040, 0.105, 1.0),
        haze: Color::new(0.62, 0.42, 0.86, 1.0),
        floor: Color::new(0.025, 0.018, 0.050, 1.0),
        well_top: Color::new(0.040, 0.030, 0.085, 1.0),
        well_bottom: Color::new(0.015, 0.010, 0.035, 1.0),
    },
];

/// Return the localization key for a campaign level, clamping out-of-range values.
///
/// Display names are stored in the JSON catalogs and resolved by [`crate::i18n::I18n`].
pub fn level_name(level: u8) -> &'static str {
    let index = usize::from(level.clamp(1, LEVEL_COUNT)) - 1;
    LEVEL_PALETTES[index].name_key
}

fn from_palette(palette: &LevelPalette) -> Theme {
    let base = Theme::default();
    let accent = palette.accent;
    Theme {
        backdrop_top: palette.backdrop_top,
        backdrop_bottom: palette.backdrop_bottom,
        backdrop_haze: palette.haze,
        floor: palette.floor,
        architecture_dark: mix_color(palette.backdrop_bottom, palette.backdrop_top, 0.35),
        architecture_edge: accent,
        well_back_top: palette.well_top,
        well_back_bottom: palette.well_bottom,
        grid_line: with_alpha(
            mix_color(accent, Color::new(1.0, 1.0, 1.0, 1.0), 0.10),
            0.55,
        ),
        frame_dark: mix_color(palette.backdrop_bottom, accent, 0.08),
        frame_mid: mix_color(palette.backdrop_top, accent, 0.24),
        frame_light: mix_color(palette.backdrop_top, accent, 0.46),
        frame_accent: accent,
        pedestal_dark: mix_color(palette.backdrop_bottom, accent, 0.06),
        pedestal_mid: mix_color(palette.backdrop_bottom, accent, 0.14),
        pedestal_top: mix_color(palette.backdrop_bottom, accent, 0.26),
        pedestal_trim: mix_color(accent, Color::new(1.0, 1.0, 1.0, 1.0), 0.10),
        ..base
    }
}

impl Theme {
    /// Return the base color for a tetromino kind.
    pub fn piece_color(&self, kind: TetrominoKind) -> Color {
        self.piece_colors[kind.index()]
    }

    /// Build the curated palette for a campaign level from one through ten.
    ///
    /// Out-of-range levels clamp to the nearest valid level. Level one returns
    /// [`Theme::default`] exactly; every other level supplies its own distinct
    /// backdrop, haze, accent, frame, well, and pedestal colors while keeping
    /// the classic tetromino colors and lighting strengths.
    pub fn for_level(level: u8) -> Self {
        let clamped = level.clamp(1, LEVEL_COUNT);
        if clamped == 1 {
            return Self::default();
        }
        from_palette(&LEVEL_PALETTES[usize::from(clamped) - 1])
    }
}

/// Multiply a color's RGB channels by a shading factor while preserving alpha.
///
/// Channels are clamped to the valid zero-to-one range.
pub fn shade(color: Color, factor: f32) -> Color {
    let factor = factor.max(0.0);
    Color::new(
        (color.r * factor).clamp(0.0, 1.0),
        (color.g * factor).clamp(0.0, 1.0),
        (color.b * factor).clamp(0.0, 1.0),
        color.a.clamp(0.0, 1.0),
    )
}

/// Linearly interpolate between two colors, including their alpha channels.
pub fn mix_color(first: Color, second: Color, amount: f32) -> Color {
    let amount = amount.clamp(0.0, 1.0);
    Color::new(
        first.r + (second.r - first.r) * amount,
        first.g + (second.g - first.g) * amount,
        first.b + (second.b - first.b) * amount,
        first.a + (second.a - first.a) * amount,
    )
}

/// Replace a color's alpha channel with the supplied value.
pub fn with_alpha(color: Color, alpha: f32) -> Color {
    Color::new(color.r, color.g, color.b, alpha.clamp(0.0, 1.0))
}

#[cfg(test)]
mod tests {
    use super::{Theme, level_name, mix_color, shade, with_alpha};
    use crate::game::LEVEL_COUNT;
    use crate::graphics::Color;
    use crate::rules::TetrominoKind;

    fn close(first: f32, second: f32) -> bool {
        (first - second).abs() < 0.000_01
    }

    #[test]
    fn level_one_theme_matches_default_palette() {
        let default = Theme::default();
        let first = Theme::for_level(1);
        assert!(close(first.frame_accent.r, default.frame_accent.r));
        assert!(close(first.frame_accent.g, default.frame_accent.g));
        assert!(close(first.frame_accent.b, default.frame_accent.b));
        assert!(close(first.backdrop_top.r, default.backdrop_top.r));
        assert!(close(first.backdrop_bottom.b, default.backdrop_bottom.b));
        assert!(close(first.backdrop_haze.g, default.backdrop_haze.g));
        assert!(close(first.piece_colors[0].g, default.piece_colors[0].g));
    }

    #[test]
    fn ten_level_palettes_are_all_distinct() {
        let themes: Vec<Theme> = (1..=LEVEL_COUNT).map(Theme::for_level).collect();
        assert_eq!(themes.len(), 10);
        for (outer, first) in themes.iter().enumerate() {
            for second in themes.iter().skip(outer + 1) {
                let accent_diff = (first.frame_accent.r - second.frame_accent.r).abs()
                    + (first.frame_accent.g - second.frame_accent.g).abs()
                    + (first.frame_accent.b - second.frame_accent.b).abs();
                let backdrop_diff = (first.backdrop_top.r - second.backdrop_top.r).abs()
                    + (first.backdrop_top.g - second.backdrop_top.g).abs()
                    + (first.backdrop_bottom.b - second.backdrop_bottom.b).abs();
                let haze_diff = (first.backdrop_haze.r - second.backdrop_haze.r).abs()
                    + (first.backdrop_haze.g - second.backdrop_haze.g).abs()
                    + (first.backdrop_haze.b - second.backdrop_haze.b).abs();
                assert!(
                    accent_diff > 0.08 || backdrop_diff > 0.02 || haze_diff > 0.08,
                    "themes at indices {outer} and {} are too similar",
                    outer + 1
                );
            }
        }
    }

    #[test]
    fn level_themes_preserve_piece_colors_and_lighting() {
        let base = Theme::default();
        for level in 1..=LEVEL_COUNT {
            let theme = Theme::for_level(level);
            assert!(close(theme.ambient, base.ambient));
            assert!(close(theme.key_strength, base.key_strength));
            assert!(close(theme.fill_strength, base.fill_strength));
            assert!(close(theme.ghost_alpha, base.ghost_alpha));
            for kind in TetrominoKind::ALL {
                let color = theme.piece_color(kind);
                let base_color = base.piece_color(kind);
                assert!(close(color.r, base_color.r));
                assert!(close(color.g, base_color.g));
                assert!(close(color.b, base_color.b));
            }
            assert!(theme.frame_accent.a > 0.9);
            assert!(theme.backdrop_top.a > 0.9);
        }
    }

    #[test]
    fn levels_clamp_and_names_cover_ten_levels() {
        let low = Theme::for_level(0);
        let high = Theme::for_level(99);
        let first = Theme::for_level(1);
        let tenth = Theme::for_level(10);
        assert!(close(low.frame_accent.b, first.frame_accent.b));
        assert!(close(high.frame_accent.r, tenth.frame_accent.r));
        for level in 1..=LEVEL_COUNT {
            assert!(!level_name(level).is_empty());
            assert!(level_name(level).is_ascii());
        }
        assert_eq!(level_name(0), level_name(1));
        assert_eq!(level_name(200), level_name(LEVEL_COUNT));
        for outer in 1..=LEVEL_COUNT {
            for inner in (outer + 1)..=LEVEL_COUNT {
                assert_ne!(level_name(outer), level_name(inner));
            }
        }
    }

    #[test]
    fn default_theme_maps_each_kind_to_a_distinct_color() {
        let theme = Theme::default();
        for (index, kind) in TetrominoKind::ALL.iter().enumerate() {
            assert_eq!(kind.index(), index);
            let color = theme.piece_color(*kind);
            assert!(close(color.r, theme.piece_colors[index].r));
            assert!(close(color.g, theme.piece_colors[index].g));
            assert!(close(color.b, theme.piece_colors[index].b));
            assert!(close(color.a, 1.0));
        }
        for (outer, first) in theme.piece_colors.iter().enumerate() {
            for second in theme.piece_colors.iter().skip(outer + 1) {
                assert!(
                    (first.r - second.r).abs() > 0.01
                        || (first.g - second.g).abs() > 0.01
                        || (first.b - second.b).abs() > 0.01
                );
            }
        }
    }

    #[test]
    fn shade_clamps_rgb_and_preserves_alpha() {
        let bright = shade(Color::new(0.8, 0.8, 0.8, 0.4), 2.0);
        assert!(close(bright.r, 1.0));
        assert!(close(bright.g, 1.0));
        assert!(close(bright.b, 1.0));
        assert!(close(bright.a, 0.4));

        let dark = shade(Color::new(0.5, 0.4, 0.3, 1.0), -3.0);
        assert!(close(dark.r, 0.0));
        assert!(close(dark.g, 0.0));
        assert!(close(dark.b, 0.0));
    }

    #[test]
    fn mix_color_interpolates_rgb_and_alpha() {
        let first = Color::new(0.0, 0.2, 0.4, 0.5);
        let second = Color::new(1.0, 0.6, 0.8, 1.0);
        let midpoint = mix_color(first, second, 0.5);
        assert!(close(midpoint.r, 0.5));
        assert!(close(midpoint.g, 0.4));
        assert!(close(midpoint.b, 0.6));
        assert!(close(midpoint.a, 0.75));

        let start = mix_color(first, second, -1.0);
        assert!(close(start.r, first.r));
        let end = mix_color(first, second, 4.0);
        assert!(close(end.r, second.r));
    }

    #[test]
    fn with_alpha_replaces_and_clamps_alpha() {
        let color = with_alpha(Color::new(0.1, 0.2, 0.3, 0.9), -0.5);
        assert!(close(color.a, 0.0));
        assert!(close(color.r, 0.1));
        let opaque = with_alpha(color, 4.0);
        assert!(close(opaque.a, 1.0));
    }
}
