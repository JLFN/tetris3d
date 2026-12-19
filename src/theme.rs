//! Central color palette and lighting parameters for the 3D presentation.
//!
//! The rules engine never reads this module. Renderers select a [`Theme`],
//! derive per-face shading with the light intensities stored here, and draw
//! the scene using macroquad colors only.

use macroquad::prelude::Color;

use crate::rules::TetrominoKind;

/// Complete visual palette and lighting configuration for one scene.
///
/// [`Theme::default`] supplies a deep midnight arcade palette with cyan
/// framing and saturated tetromino colors. Later presentation layers can
/// derive level-specific variants while keeping the same shading contract.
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

impl Theme {
    /// Return the base color for a tetromino kind.
    pub fn piece_color(&self, kind: TetrominoKind) -> Color {
        self.piece_colors[kind.index()]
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
    use super::{Theme, mix_color, shade, with_alpha};
    use crate::rules::TetrominoKind;
    use macroquad::prelude::Color;

    fn close(first: f32, second: f32) -> bool {
        (first - second).abs() < 0.000_01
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
