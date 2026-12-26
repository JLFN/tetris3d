//! Safe CPU drawing primitives for the portable desktop renderer.
//!
//! The canvas uses the same 0RGB pixel representation as softbuffer. All
//! drawing is performed through owned values and checked slice access; the
//! crate does not need unsafe code or a GPU context.

use font8x8::{BASIC_FONTS, LATIN_FONTS, UnicodeFonts};

pub use glam::{Vec2, Vec3, vec2, vec3};

/// A red, green, blue, and alpha color with normalized channels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Color {
    /// Red channel in the zero-to-one range.
    pub r: f32,
    /// Green channel in the zero-to-one range.
    pub g: f32,
    /// Blue channel in the zero-to-one range.
    pub b: f32,
    /// Alpha channel in the zero-to-one range.
    pub a: f32,
}

impl Color {
    /// Create a color from normalized channels.
    pub const fn new(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self { r, g, b, a }
    }

    /// Convert to softbuffer's 0RGB representation, ignoring alpha.
    pub fn to_rgb(self) -> u32 {
        (u32::from(channel(self.r)) << 16)
            | (u32::from(channel(self.g)) << 8)
            | u32::from(channel(self.b))
    }
}

fn channel(value: f32) -> u8 {
    (value.clamp(0.0, 1.0) * 255.0).round() as u8
}

/// A perspective camera used by the software projector.
#[derive(Clone, Copy, Debug)]
pub struct Camera3D {
    /// Camera position in world coordinates.
    pub position: Vec3,
    /// Point the camera looks at.
    pub target: Vec3,
    /// Camera up direction.
    pub up: Vec3,
    /// Vertical field of view in radians.
    pub fovy: f32,
    /// Optional viewport aspect ratio.
    pub aspect: Option<f32>,
}

/// A projected screen point and its positive view-space depth.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ProjectedPoint {
    /// Screen coordinates in pixels, with the origin at the upper left.
    pub screen: Vec2,
    /// Distance along the camera forward axis.
    pub depth: f32,
}

/// Project a world point into a viewport.
///
/// Returns `None` when the point is behind the camera or too close to the
/// near plane. The aspect ratio defaults to one when it is not supplied.
pub fn project_point(
    point: Vec3,
    camera: &Camera3D,
    width: usize,
    height: usize,
) -> Option<ProjectedPoint> {
    let forward = (camera.target - camera.position).normalize();
    let right = forward.cross(camera.up).normalize();
    let up = right.cross(forward).normalize();
    let relative = point - camera.position;
    let depth = relative.dot(forward);
    if depth <= 0.1 {
        return None;
    }
    let aspect = camera.aspect.unwrap_or(1.0).clamp(0.1, 10.0);
    let focal = (camera.fovy * 0.5).tan().recip();
    let ndc_x = relative.dot(right) / depth * focal / aspect;
    let ndc_y = relative.dot(up) / depth * focal;
    let screen = vec2(
        (ndc_x * 0.5 + 0.5) * width as f32,
        (0.5 - ndc_y * 0.5) * height as f32,
    );
    Some(ProjectedPoint { screen, depth })
}

/// Return the width of a bitmap-font string in pixels.
pub fn text_width(text: &str, size: f32) -> f32 {
    text.chars().count() as f32 * 8.0 * glyph_scale(size)
}

fn glyph_scale(size: f32) -> f32 {
    (size / 8.0).round().max(1.0)
}

/// An owned CPU framebuffer with basic 2D and bitmap-text drawing operations.
#[derive(Clone, Debug)]
pub struct Canvas {
    width: usize,
    height: usize,
    pixels: Vec<u32>,
}

impl Canvas {
    /// Create a black canvas with the requested pixel dimensions.
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            pixels: vec![0; width.saturating_mul(height)],
        }
    }

    /// Return the canvas width in pixels.
    pub const fn width(&self) -> usize {
        self.width
    }

    /// Return the canvas height in pixels.
    pub const fn height(&self) -> usize {
        self.height
    }

    /// Return the row-major 0RGB pixels.
    pub fn pixels(&self) -> &[u32] {
        &self.pixels
    }

    /// Fill the entire canvas with a color.
    pub fn clear(&mut self, color: Color) {
        let pixel = color.to_rgb();
        self.pixels.fill(pixel);
    }

    /// Fill a rectangle, clipping it to the canvas.
    pub fn fill_rect(&mut self, x: f32, y: f32, width: f32, height: f32, color: Color) {
        if width <= 0.0 || height <= 0.0 {
            return;
        }
        let x0 = (x.floor() as i32).clamp(0, self.width as i32);
        let y0 = (y.floor() as i32).clamp(0, self.height as i32);
        let x1 = ((x + width).ceil() as i32).clamp(0, self.width as i32);
        let y1 = ((y + height).ceil() as i32).clamp(0, self.height as i32);
        for py in y0..y1 {
            for px in x0..x1 {
                self.set_pixel(px, py, color);
            }
        }
    }

    /// Draw a rectangular outline with the requested thickness.
    pub fn stroke_rect(
        &mut self,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        thickness: f32,
        color: Color,
    ) {
        let thickness = thickness.max(1.0);
        self.fill_rect(x, y, width, thickness, color);
        self.fill_rect(x, y + height - thickness, width, thickness, color);
        self.fill_rect(x, y, thickness, height, color);
        self.fill_rect(x + width - thickness, y, thickness, height, color);
    }

    /// Draw a clipped line using a bounded digital differential analyzer.
    pub fn line(&mut self, start: Vec2, end: Vec2, color: Color) {
        let dx = end.x - start.x;
        let dy = end.y - start.y;
        if !dx.is_finite() || !dy.is_finite() {
            return;
        }
        let steps = dx.abs().max(dy.abs()).ceil() as usize;
        if steps == 0 {
            self.set_pixel(start.x as i32, start.y as i32, color);
            return;
        }
        let steps = steps.min(8_192);
        for step in 0..=steps {
            let amount = step as f32 / steps as f32;
            self.set_pixel(
                (start.x + dx * amount).round() as i32,
                (start.y + dy * amount).round() as i32,
                color,
            );
        }
    }

    /// Draw a string with embedded basic and extended-Latin bitmap glyphs.
    ///
    /// Unsupported characters are rendered as question marks. The size is
    /// the approximate glyph height in pixels.
    pub fn text(&mut self, text: &str, x: f32, y: f32, size: f32, color: Color) {
        let scale = glyph_scale(size);
        let mut cursor = x;
        for character in text.chars() {
            let glyph = BASIC_FONTS
                .get(character)
                .or_else(|| LATIN_FONTS.get(character))
                .or_else(|| BASIC_FONTS.get('?'));
            if let Some(rows) = glyph {
                for (row, bits) in rows.iter().enumerate() {
                    for column in 0..8 {
                        if bits & (1_u8 << column) != 0 {
                            self.fill_rect(
                                cursor + column as f32 * scale,
                                y + row as f32 * scale,
                                scale,
                                scale,
                                color,
                            );
                        }
                    }
                }
            }
            cursor += 8.0 * scale;
        }
    }

    /// Fill a convex or concave polygon using scanline even-odd filling.
    pub fn fill_polygon(&mut self, points: &[Vec2], color: Color) {
        if points.len() < 3 {
            return;
        }
        let min_y = points
            .iter()
            .fold(f32::INFINITY, |value, point| value.min(point.y));
        let max_y = points
            .iter()
            .fold(f32::NEG_INFINITY, |value, point| value.max(point.y));
        let first = (min_y.floor() as i32).clamp(0, self.height as i32);
        let last = (max_y.ceil() as i32).clamp(0, self.height as i32);
        for y in first..last {
            let scan_y = y as f32 + 0.5;
            let mut intersections = Vec::new();
            for index in 0..points.len() {
                let a = points[index];
                let b = points[(index + 1) % points.len()];
                if (a.y <= scan_y && b.y > scan_y) || (b.y <= scan_y && a.y > scan_y) {
                    let amount = (scan_y - a.y) / (b.y - a.y);
                    intersections.push(a.x + (b.x - a.x) * amount);
                }
            }
            intersections.sort_by(f32::total_cmp);
            for pair in intersections.as_chunks::<2>().0 {
                self.fill_rect(pair[0], y as f32, pair[1] - pair[0], 1.0, color);
            }
        }
    }

    fn set_pixel(&mut self, x: i32, y: i32, color: Color) {
        if x < 0 || y < 0 || x >= self.width as i32 || y >= self.height as i32 {
            return;
        }
        let index = y as usize * self.width + x as usize;
        let Some(pixel) = self.pixels.get_mut(index) else {
            return;
        };
        let alpha = color.a.clamp(0.0, 1.0);
        if alpha >= 1.0 {
            *pixel = color.to_rgb();
            return;
        }
        if alpha <= 0.0 {
            return;
        }
        let old = *pixel;
        let old_r = (old >> 16) & 0xff;
        let old_g = (old >> 8) & 0xff;
        let old_b = old & 0xff;
        let new_r = channel(color.r);
        let new_g = channel(color.g);
        let new_b = channel(color.b);
        let blend = |old: u32, new: u8| -> u8 {
            (old as f32 * (1.0 - alpha) + new as f32 * alpha).round() as u8
        };
        *pixel = (u32::from(blend(old_r, new_r)) << 16)
            | (u32::from(blend(old_g, new_g)) << 8)
            | u32::from(blend(old_b, new_b));
    }
}

#[cfg(test)]
mod tests {
    use super::{Camera3D, Canvas, Color, project_point, text_width};
    use crate::graphics::vec3;

    #[test]
    fn canvas_clips_and_blends_pixels() {
        let mut canvas = Canvas::new(4, 4);
        canvas.fill_rect(-2.0, -2.0, 4.0, 4.0, Color::new(1.0, 0.0, 0.0, 1.0));
        assert_eq!(canvas.pixels()[0], 0x00ff_0000);
        canvas.fill_rect(0.0, 0.0, 1.0, 1.0, Color::new(0.0, 0.0, 1.0, 0.5));
        assert_ne!(canvas.pixels()[0], 0x00ff_0000);
    }

    #[test]
    fn bitmap_text_supports_swedish_latin_characters() {
        let mut canvas = Canvas::new(160, 32);
        canvas.text("POÄNG ÅÖ", 0.0, 0.0, 16.0, Color::new(1.0, 1.0, 1.0, 1.0));
        assert!(canvas.pixels().iter().any(|pixel| *pixel != 0));
        assert!(text_width("POÄNG", 16.0) > 0.0);
    }

    #[test]
    fn bitmap_text_matches_font8x8_l_glyph() {
        let mut canvas = Canvas::new(8, 8);
        canvas.text("L", 0.0, 0.0, 8.0, Color::new(1.0, 1.0, 1.0, 1.0));

        // font8x8 0.3.1 src/basic.rs:775-786 documents this L glyph with
        // bit zero at the left, so the expected pixels are explicit here.
        let expected_rows = [
            "####....", ".##.....", ".##.....", ".##.....", ".##...#.", ".##..##.", "#######.",
            "........",
        ];
        for (row, expected_row) in expected_rows.iter().enumerate() {
            for (column, expected_pixel) in expected_row.bytes().enumerate() {
                let expected_color = if expected_pixel == b'#' {
                    0x00ff_ffff_u32
                } else {
                    0
                };
                assert_eq!(
                    canvas.pixels()[row * 8 + column],
                    expected_color,
                    "unexpected pixel at column {column}, row {row}"
                );
            }
        }
    }

    #[test]
    fn projection_preserves_screen_directions() {
        let camera = Camera3D {
            position: vec3(0.0, 0.0, 10.0),
            target: vec3(0.0, 0.0, 0.0),
            up: vec3(0.0, 1.0, 0.0),
            fovy: 1.0,
            aspect: Some(1.0),
        };
        let left = project_point(vec3(-1.0, 0.0, 0.0), &camera, 100, 100);
        let right = project_point(vec3(1.0, 0.0, 0.0), &camera, 100, 100);
        let top = project_point(vec3(0.0, 1.0, 0.0), &camera, 100, 100);
        let bottom = project_point(vec3(0.0, -1.0, 0.0), &camera, 100, 100);
        let (Some(left), Some(right), Some(top), Some(bottom)) = (left, right, top, bottom) else {
            panic!("projection should succeed");
        };
        assert!(left.screen.x < 50.0 && right.screen.x > 50.0);
        assert!(top.screen.y < 50.0 && bottom.screen.y > 50.0);
    }

    #[test]
    fn projection_returns_screen_coordinates_and_depth() {
        let camera = Camera3D {
            position: vec3(0.0, 0.0, 10.0),
            target: vec3(0.0, 0.0, 0.0),
            up: vec3(0.0, 1.0, 0.0),
            fovy: 1.0,
            aspect: Some(1.0),
        };
        let projected = project_point(vec3(0.0, 0.0, 0.0), &camera, 100, 100);
        assert!(projected.is_some());
        let projected = projected.unwrap_or_else(|| panic!("projection should succeed"));
        assert!((projected.screen.x - 50.0).abs() < 0.001);
        assert!((projected.screen.y - 50.0).abs() < 0.001);
        assert!(projected.depth > 0.0);
        assert!(project_point(vec3(0.0, 0.0, 20.0), &camera, 100, 100).is_none());
    }
}
