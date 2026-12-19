//! Three-dimensional presentation for the Tetris playfield.
//!
//! The renderer consumes the rules and game APIs without owning any game
//! state. Every frame is drawn from immutable game queries: locked board
//! cells, the active falling piece, and its ghost landing position.
//!
//! World axes: columns map to X, rows map to Y with positive Y upward, and
//! the camera sits on the positive Z side looking toward the well.

use macroquad::prelude::*;

use crate::game::Game;
use crate::rules::{ActivePiece, BOARD_HEIGHT, BOARD_WIDTH, Coord};
use crate::theme::{Theme, mix_color, shade, with_alpha};

/// Duration in seconds of a line-clear burst effect.
pub const LINE_BURST_DURATION: f32 = 0.55;

/// Duration in seconds of the camera shake effect.
pub const SHAKE_DURATION: f32 = 0.30;

/// Maximum amplitude in world units of the soft camera shake.
pub const MAX_SHAKE_AMPLITUDE: f32 = 0.36;

/// Short-lived visual effects layered over the 3D scene.
///
/// The effect state is purely visual and never feeds back into the rules.
/// Line clears record the cleared row indices for expanding beams and sparks,
/// and both line clears and hard drops start a decaying camera shake whose
/// amplitude stays bounded by [`MAX_SHAKE_AMPLITUDE`].
#[derive(Clone, Debug, Default)]
pub struct Effects {
    burst_rows: Vec<i32>,
    burst_age: f32,
    shake_age: f32,
    shake_strength: f32,
}

impl Effects {
    /// Create an idle effect state with no active bursts or shake.
    pub fn new() -> Self {
        Self::default()
    }

    /// Start a line-clear burst across the supplied cleared board rows.
    pub fn trigger_line_clear(&mut self, rows: &[i32]) {
        self.burst_rows.clear();
        self.burst_rows.extend_from_slice(rows);
        self.burst_age = 0.0;
        let clear_strength = (0.16 + 0.04 * rows.len() as f32).min(MAX_SHAKE_AMPLITUDE);
        if clear_strength >= self.shake_amplitude() {
            self.shake_strength = clear_strength;
            self.shake_age = 0.0;
        }
    }

    /// Start a subtle camera shake for a hard drop of `cells` rows.
    ///
    /// A zero-cell drop is ignored because the piece locked on contact.
    pub fn trigger_hard_drop(&mut self, cells: u32) {
        if cells == 0 {
            return;
        }
        let drop_strength = (0.045 + 0.008 * cells as f32).min(0.20);
        if drop_strength >= self.shake_amplitude() {
            self.shake_strength = drop_strength;
            self.shake_age = 0.0;
        }
    }

    /// Advance effect timers by `dt` seconds, clamped to non-negative time.
    pub fn advance(&mut self, dt: f32) {
        let dt = dt.max(0.0);
        self.burst_age += dt;
        self.shake_age += dt;
        if self.burst_age >= LINE_BURST_DURATION {
            self.burst_rows.clear();
            self.burst_age = LINE_BURST_DURATION;
        }
        if self.shake_age >= SHAKE_DURATION {
            self.shake_strength = 0.0;
            self.shake_age = SHAKE_DURATION;
        }
    }

    /// Row indices currently covered by the line-clear burst.
    pub fn burst_rows(&self) -> &[i32] {
        &self.burst_rows
    }

    /// Remaining burst intensity from one at trigger down to zero.
    pub fn burst_strength(&self) -> f32 {
        if self.burst_rows.is_empty() {
            return 0.0;
        }
        (1.0 - self.burst_age / LINE_BURST_DURATION).clamp(0.0, 1.0)
    }

    /// Current decaying amplitude of the camera shake in world units.
    pub fn shake_amplitude(&self) -> f32 {
        if self.shake_age >= SHAKE_DURATION {
            return 0.0;
        }
        let envelope = 1.0 - self.shake_age / SHAKE_DURATION;
        (self.shake_strength * envelope * envelope).clamp(0.0, MAX_SHAKE_AMPLITUDE)
    }

    /// World-space camera offset for the current shake state at `elapsed`.
    pub fn shake_offset(&self, elapsed: f32) -> Vec3 {
        let amplitude = self.shake_amplitude();
        if amplitude <= 0.0 {
            return Vec3::ZERO;
        }
        vec3(
            (elapsed * 67.0).sin() * amplitude,
            (elapsed * 83.0 + 0.6).sin() * amplitude * 0.75,
            (elapsed * 53.0 + 1.1).sin() * amplitude * 0.35,
        )
    }
}

/// Width and height of one board cell in world units.
pub const CELL_SIZE: f32 = 1.0;

/// Edge length of a solid cube along X and Y.
pub const CUBE_SIZE: f32 = 0.90;

/// Depth of a solid cube along Z.
pub const CUBE_DEPTH: f32 = 0.84;

/// Z coordinate of the back panel of the well.
const WELL_BACK_Z: f32 = -0.82;

/// Z coordinate of the grid lines drawn inside the well.
const GRID_Z: f32 = -0.74;

/// Y coordinate of the horizontal floor plane below the pedestal.
const FLOOR_Y: f32 = -13.30;

/// Field of view in degrees for the perspective camera.
const CAMERA_FOVY_DEGREES: f32 = 42.0;

/// Vertical center of the camera target, slightly below the board center.
const CAMERA_TARGET_Y: f32 = -1.05;

/// Base camera distance from the target along Z.
const CAMERA_BASE_Z: f32 = 33.0;

/// Left inner pad of the well in world X coordinates.
const WELL_LEFT: f32 = -5.0;

/// Right inner pad of the well in world X coordinates.
const WELL_RIGHT: f32 = 5.0;

/// Bottom inner pad of the well in world Y coordinates.
const WELL_BOTTOM: f32 = -10.0;

/// Top inner pad of the well in world Y coordinates.
const WELL_TOP: f32 = 10.0;

/// World-space center of a board cell on the well plane.
///
/// Column zero centers at X = -4.5 and column nine at X = 4.5. Row zero
/// centers at Y = 9.5 and row nineteen at Y = -9.5.
pub fn cell_center(column: i32, row: i32) -> Vec3 {
    let x = (column as f32 + 0.5 - BOARD_WIDTH as f32 * 0.5) * CELL_SIZE;
    let y = (BOARD_HEIGHT as f32 * 0.5 - 0.5 - row as f32) * CELL_SIZE;
    vec3(x, y, 0.0)
}

/// True when a board coordinate lies inside the visible ten-by-twenty well.
pub fn is_visible_cell(column: i32, row: i32) -> bool {
    (0..BOARD_WIDTH).contains(&column) && (0..BOARD_HEIGHT).contains(&row)
}

/// Cells to draw for a ghost piece, excluding active overlap and off-screen rows.
pub fn ghost_cells(ghost: ActivePiece, active: Option<ActivePiece>) -> Vec<Coord> {
    let active_cells = active.map(|piece| piece.cells());
    ghost
        .cells()
        .into_iter()
        .filter(|cell| {
            if !is_visible_cell(cell.0, cell.1) {
                return false;
            }
            match active_cells {
                Some(cells) => !cells.contains(cell),
                None => true,
            }
        })
        .collect()
}

/// Normalized direction pointing from the scene toward the warm key light.
fn key_light_direction() -> Vec3 {
    vec3(-0.35, 0.85, 0.40).normalize()
}

/// Normalized direction pointing from the scene toward the cool fill light.
fn fill_light_direction() -> Vec3 {
    vec3(0.72, -0.10, 0.68).normalize()
}

/// Luminance multiplier for a surface facing `normal`.
///
/// Combines the ambient term with positive key and fill contributions from
/// the supplied theme, mirroring a simple two-light studio rig.
pub fn face_light_factor(theme: &Theme, normal: Vec3) -> f32 {
    let key = normal.dot(key_light_direction()).max(0.0) * theme.key_strength;
    let fill = normal.dot(fill_light_direction()).max(0.0) * theme.fill_strength;
    theme.ambient + key + fill
}

/// Perspective camera with a subtle slow drift across position and aim.
///
/// The aspect ratio is clamped to a sane range and narrow windows pull the
/// camera farther back so the framed well remains inside the viewport.
pub fn camera_for_time(elapsed: f32, aspect: f32) -> Camera3D {
    let aspect = aspect.clamp(0.5, 3.0);
    let zoom = (1.25 / aspect).clamp(1.0, 1.6);
    let drift_x = (elapsed * 0.23).sin() * 0.55;
    let drift_y = (elapsed * 0.19 + 0.8).sin() * 0.30;
    let drift_z = (elapsed * 0.15).sin() * 0.45;
    let target = vec3(0.0, CAMERA_TARGET_Y, 0.0);
    let offset = vec3(2.6 + drift_x, 1.95 + drift_y, CAMERA_BASE_Z + drift_z) - target;
    let position = target + offset * zoom;
    Camera3D {
        position,
        target,
        up: vec3(0.0, 1.0, 0.0),
        fovy: CAMERA_FOVY_DEGREES.to_radians(),
        aspect: Some(aspect),
        projection: Projection::Perspective,
        render_target: None,
        viewport: None,
        z_near: 0.1,
        z_far: 160.0,
    }
}

/// Scene renderer holding a visual palette and lighting parameters.
#[derive(Clone, Debug, Default)]
pub struct Renderer {
    theme: Theme,
}

impl Renderer {
    /// Build a renderer from a palette and lighting configuration.
    pub fn new(theme: Theme) -> Self {
        Self { theme }
    }

    /// Read the palette currently used by the renderer.
    pub fn theme(&self) -> &Theme {
        &self.theme
    }

    /// Draw one complete frame of the game world.
    ///
    /// The renderer selects the palette for the game's current level, clears
    /// the background, installs its perspective camera with any active soft
    /// shake, draws the layered scene, playfield, and effect bursts, and
    /// restores the default screen camera before returning.
    pub fn draw(&mut self, game: &Game, elapsed: f32, effects: &Effects) {
        self.theme = Theme::for_level(game.level());
        clear_background(self.theme.backdrop_top);
        let aspect = (screen_width() / screen_height().max(1.0)).clamp(0.5, 3.0);
        let mut camera = camera_for_time(elapsed, aspect);
        let shake = effects.shake_offset(elapsed);
        camera.position += shake;
        camera.target += shake * 0.35;
        set_camera(&camera);

        self.draw_backdrop();
        self.draw_floor();
        self.draw_architecture(elapsed);
        self.draw_haze();
        self.draw_pedestal();
        self.draw_well();
        self.draw_frame(elapsed);
        self.draw_board(game);
        self.draw_ghost(game);
        self.draw_active(game);
        self.draw_line_bursts(effects);

        set_default_camera();
    }

    fn draw_backdrop(&self) {
        self.draw_vertical_gradient(
            vec3(-28.0, -20.0, -9.5),
            vec2(56.0, 40.0),
            self.theme.backdrop_bottom,
            self.theme.backdrop_top,
            36,
        );
    }

    fn draw_floor(&self) {
        draw_plane(
            vec3(0.0, FLOOR_Y, -4.0),
            vec2(48.0, 44.0),
            None,
            self.theme.floor,
        );
        let line_color = with_alpha(self.theme.architecture_edge, 0.16);
        for index in 0..9 {
            let z = -16.0 + index as f32 * 5.0;
            draw_line_3d(
                vec3(-22.0, FLOOR_Y + 0.01, z),
                vec3(22.0, FLOOR_Y + 0.01, z),
                line_color,
            );
        }
        for index in 0..9 {
            let x = -16.0 + index as f32 * 4.0;
            draw_line_3d(
                vec3(x, FLOOR_Y + 0.01, -18.0),
                vec3(x, FLOOR_Y + 0.01, 18.0),
                line_color,
            );
        }
    }

    fn draw_architecture(&self, elapsed: f32) {
        let columns = [
            (-13.6_f32, 1.9_f32, -6.2_f32, 0.0_f32),
            (-9.4_f32, 1.25_f32, -4.7_f32, 1.3_f32),
            (9.4_f32, 1.25_f32, -4.7_f32, 2.6_f32),
            (13.6_f32, 1.9_f32, -6.2_f32, 3.9_f32),
        ];
        for (x, width, z, phase) in columns {
            self.draw_shaded_box(
                vec3(x, 2.5, z),
                vec3(width, 31.0, 1.5),
                self.theme.architecture_dark,
                1.0,
            );
            let pulse = 0.5 + 0.5 * (elapsed * 0.9 + phase).sin();
            let strip_color = mix_color(
                self.theme.architecture_edge,
                Color::new(1.0, 1.0, 1.0, 1.0),
                0.15 + 0.25 * pulse,
            );
            let inward = -x.signum();
            let strip_x = x + inward * (width * 0.5 - 0.16);
            self.draw_shaded_box(
                vec3(strip_x, 2.5, z + 0.78),
                vec3(0.11, 27.0, 0.08),
                strip_color,
                1.0,
            );
            self.draw_shaded_box(
                vec3(x, 16.2, z + 0.76),
                vec3(width + 0.12, 0.16, 0.10),
                mix_color(self.theme.architecture_edge, strip_color, 0.5),
                1.0,
            );
        }
    }

    fn draw_haze(&self) {
        let haze = self.theme.backdrop_haze;
        draw_affine_parallelogram(
            vec3(-9.5, -13.0, -3.4),
            vec3(19.0, 0.0, 0.0),
            vec3(0.0, 27.0, 0.0),
            None,
            with_alpha(haze, 0.07),
        );
        draw_affine_parallelogram(
            vec3(-7.4, -11.8, -2.9),
            vec3(14.8, 0.0, 0.0),
            vec3(0.0, 24.2, 0.0),
            None,
            with_alpha(haze, 0.06),
        );
    }

    fn draw_pedestal(&self) {
        self.draw_shaded_box(
            vec3(0.0, -11.30, 0.0),
            vec3(8.8, 0.80, 2.9),
            self.theme.pedestal_mid,
            1.0,
        );
        self.draw_shaded_box(
            vec3(0.0, -12.00, 0.15),
            vec3(11.4, 0.90, 3.9),
            self.theme.pedestal_top,
            1.0,
        );
        self.draw_shaded_box(
            vec3(0.0, -12.75, 0.25),
            vec3(14.2, 1.10, 4.7),
            self.theme.pedestal_dark,
            1.0,
        );
        self.draw_shaded_box(
            vec3(0.0, -11.30, 1.50),
            vec3(8.2, 0.09, 0.08),
            self.theme.pedestal_trim,
            1.0,
        );
        self.draw_shaded_box(
            vec3(0.0, -12.55, 2.65),
            vec3(13.6, 0.11, 0.08),
            self.theme.pedestal_trim,
            1.0,
        );
    }

    fn draw_well(&self) {
        self.draw_vertical_gradient(
            vec3(WELL_LEFT, WELL_BOTTOM, WELL_BACK_Z),
            vec2(WELL_RIGHT - WELL_LEFT, WELL_TOP - WELL_BOTTOM),
            self.theme.well_back_bottom,
            self.theme.well_back_top,
            28,
        );
        let grid = self.theme.grid_line;
        for column in 0..=BOARD_WIDTH {
            let x = WELL_LEFT + column as f32 * CELL_SIZE;
            draw_line_3d(
                vec3(x, WELL_BOTTOM, GRID_Z),
                vec3(x, WELL_TOP, GRID_Z),
                grid,
            );
        }
        for row in 0..=BOARD_HEIGHT {
            let y = WELL_TOP - row as f32 * CELL_SIZE;
            draw_line_3d(
                vec3(WELL_LEFT, y, GRID_Z),
                vec3(WELL_RIGHT, y, GRID_Z),
                grid,
            );
        }
    }

    fn draw_frame(&self, elapsed: f32) {
        let glow = 0.82 + 0.18 * (elapsed * 0.7).sin();
        let accent = with_alpha(self.theme.frame_accent, glow);
        for side in [-1.0_f32, 1.0_f32] {
            let pillar_x = side * 5.42;
            self.draw_shaded_box(
                vec3(pillar_x, 0.0, -0.05),
                vec3(0.84, 20.4, 1.55),
                self.theme.frame_mid,
                1.0,
            );
            self.draw_shaded_box(
                vec3(side * 5.82, 0.0, 0.74),
                vec3(0.12, 20.4, 0.08),
                self.theme.frame_dark,
                1.0,
            );
            self.draw_shaded_box(
                vec3(side * 4.98, 0.0, 0.76),
                vec3(0.08, 19.6, 0.07),
                accent,
                1.0,
            );
            self.draw_shaded_box(
                vec3(pillar_x, 10.45, -0.05),
                vec3(1.18, 0.55, 1.88),
                self.theme.frame_light,
                1.0,
            );
            self.draw_shaded_box(
                vec3(pillar_x, -10.45, -0.05),
                vec3(1.18, 0.55, 1.88),
                self.theme.frame_light,
                1.0,
            );
        }
        self.draw_shaded_box(
            vec3(0.0, 10.36, -0.15),
            vec3(11.2, 0.62, 1.55),
            self.theme.frame_mid,
            1.0,
        );
        self.draw_shaded_box(vec3(0.0, 10.52, 0.66), vec3(10.3, 0.08, 0.08), accent, 1.0);
        self.draw_shaded_box(
            vec3(0.0, -10.55, -0.05),
            vec3(11.9, 1.10, 2.10),
            self.theme.frame_mid,
            1.0,
        );
        self.draw_shaded_box(vec3(0.0, -10.24, 1.04), vec3(10.8, 0.10, 0.08), accent, 1.0);
    }

    fn draw_board(&self, game: &Game) {
        let board = game.board();
        for row in 0..BOARD_HEIGHT {
            for column in 0..BOARD_WIDTH {
                if let Some(kind) = board.cell(column, row) {
                    let center = cell_center(column, row);
                    let base = self.theme.piece_color(kind);
                    self.draw_beveled_cube(center, base, 1.0);
                }
            }
        }
    }

    fn draw_ghost(&self, game: &Game) {
        let Some(ghost) = game.ghost_piece() else {
            return;
        };
        let active = game.active_piece();
        let base = self.theme.piece_color(ghost.kind);
        for (column, row) in ghost_cells(ghost, active) {
            let center = cell_center(column, row);
            let size = vec3(CUBE_SIZE * 0.93, CUBE_SIZE * 0.93, CUBE_DEPTH * 0.93);
            self.draw_shaded_box(center, size, base, self.theme.ghost_alpha);
            let edge = with_alpha(
                mix_color(base, Color::new(1.0, 1.0, 1.0, 1.0), 0.25),
                self.theme.ghost_edge_alpha,
            );
            draw_cube_wires(
                center,
                vec3(CUBE_SIZE * 0.95, CUBE_SIZE * 0.95, CUBE_DEPTH * 0.95),
                edge,
            );
        }
    }

    fn draw_active(&self, game: &Game) {
        let Some(active) = game.active_piece() else {
            return;
        };
        let base = self.theme.piece_color(active.kind);
        for (column, row) in active.cells() {
            if !is_visible_cell(column, row) {
                continue;
            }
            let center = cell_center(column, row);
            self.draw_beveled_cube(center, base, 1.05);
        }
    }

    fn draw_line_bursts(&self, effects: &Effects) {
        let strength = effects.burst_strength();
        if strength <= 0.0 {
            return;
        }
        let life = 1.0 - strength;
        let white = Color::new(1.0, 1.0, 1.0, 1.0);
        let accent = self.theme.frame_accent;
        let core = mix_color(accent, white, 0.65);
        let half_width = (WELL_RIGHT - WELL_LEFT) * 0.5 + 0.35;
        for &row in effects.burst_rows() {
            if !(0..BOARD_HEIGHT).contains(&row) {
                continue;
            }
            let y = cell_center(0, row).y;
            let glow_height = 1.5 + life * 1.2;
            draw_affine_parallelogram(
                vec3(-half_width, y - glow_height * 0.5, 0.78),
                vec3(half_width * 2.0, 0.0, 0.0),
                vec3(0.0, glow_height, 0.0),
                None,
                with_alpha(accent, strength * 0.20),
            );
            let beam_height = 0.10 + 0.85 * strength * strength;
            let beam_width = half_width * 2.0 * (0.55 + 0.45 * life.sqrt());
            draw_affine_parallelogram(
                vec3(-beam_width * 0.5, y - beam_height * 0.5, 0.94),
                vec3(beam_width, 0.0, 0.0),
                vec3(0.0, beam_height, 0.0),
                None,
                with_alpha(core, strength * 0.85),
            );
            let streak = 0.9 + life * 2.4;
            let streak_height = 0.06 + 0.04 * strength;
            for direction in [-1.0_f32, 1.0_f32] {
                let streak_y = y + direction * streak;
                draw_affine_parallelogram(
                    vec3(-half_width * 0.85, streak_y - streak_height * 0.5, 1.02),
                    vec3(half_width * 1.7, 0.0, 0.0),
                    vec3(0.0, streak_height, 0.0),
                    None,
                    with_alpha(core, strength * 0.55),
                );
            }
            let spark_size = 0.10 + 0.16 * strength;
            for spark in 0..14_u32 {
                let angle = spark as f32 * 1.7 + row as f32 * 0.37;
                let distance = life * (2.2 + (spark % 5) as f32 * 0.55);
                let dx = (angle.cos() * distance * 2.4).clamp(-half_width, half_width);
                let dy = angle.sin() * distance * 0.55 - life * life * 0.8;
                let size = spark_size * (0.6 + 0.4 * ((spark % 3) as f32 / 2.0));
                draw_affine_parallelogram(
                    vec3(dx - size * 0.5, y + dy - size * 0.5, 1.08),
                    vec3(size, 0.0, 0.0),
                    vec3(0.0, size, 0.0),
                    None,
                    with_alpha(mix_color(accent, white, 0.45), strength * 0.85),
                );
            }
        }
    }

    fn draw_vertical_gradient(
        &self,
        origin: Vec3,
        size: Vec2,
        bottom_color: Color,
        top_color: Color,
        bands: usize,
    ) {
        let bands = bands.max(1);
        let overlap = 0.004;
        for band in 0..bands {
            let t0 = band as f32 / bands as f32;
            let t1 = (band + 1) as f32 / bands as f32;
            let y0 = origin.y + size.y * t0;
            let y1 = origin.y + size.y * t1;
            let color = mix_color(bottom_color, top_color, (t0 + t1) * 0.5);
            draw_affine_parallelogram(
                vec3(origin.x, y0 - overlap, origin.z),
                vec3(size.x, 0.0, 0.0),
                vec3(0.0, (y1 - y0) + overlap * 2.0, 0.0),
                None,
                color,
            );
        }
    }

    fn draw_shaded_box(&self, center: Vec3, size: Vec3, base: Color, alpha: f32) {
        let half = size * 0.5;
        let faces = [
            (
                vec3(0.0, 0.0, 1.0),
                vec3(-half.x, -half.y, half.z),
                vec3(size.x, 0.0, 0.0),
                vec3(0.0, size.y, 0.0),
            ),
            (
                vec3(0.0, 0.0, -1.0),
                vec3(half.x, -half.y, -half.z),
                vec3(-size.x, 0.0, 0.0),
                vec3(0.0, size.y, 0.0),
            ),
            (
                vec3(1.0, 0.0, 0.0),
                vec3(half.x, -half.y, half.z),
                vec3(0.0, 0.0, -size.z),
                vec3(0.0, size.y, 0.0),
            ),
            (
                vec3(-1.0, 0.0, 0.0),
                vec3(-half.x, -half.y, -half.z),
                vec3(0.0, 0.0, size.z),
                vec3(0.0, size.y, 0.0),
            ),
            (
                vec3(0.0, 1.0, 0.0),
                vec3(-half.x, half.y, half.z),
                vec3(size.x, 0.0, 0.0),
                vec3(0.0, 0.0, -size.z),
            ),
            (
                vec3(0.0, -1.0, 0.0),
                vec3(-half.x, -half.y, -half.z),
                vec3(size.x, 0.0, 0.0),
                vec3(0.0, 0.0, size.z),
            ),
        ];
        for (normal, corner, edge_one, edge_two) in faces {
            let factor = face_light_factor(&self.theme, normal);
            let lit = shade(base, factor);
            let color = with_alpha(lit, lit.a * alpha);
            draw_affine_parallelogram(center + corner, edge_one, edge_two, None, color);
        }
    }

    fn draw_beveled_cube(&self, center: Vec3, base: Color, emphasis: f32) {
        let size = vec3(CUBE_SIZE, CUBE_SIZE, CUBE_DEPTH);
        let tint = shade(base, emphasis);
        self.draw_shaded_box(center, size, tint, 1.0);

        let hx = CUBE_SIZE * 0.5;
        let hy = CUBE_SIZE * 0.5;
        let hz = CUBE_DEPTH * 0.5;
        let bevel = 0.075;
        let inner_x = hx - bevel;
        let inner_y = hy - bevel;
        let front_z = center.z + hz + 0.004;

        let white = Color::new(1.0, 1.0, 1.0, 1.0);
        let top_light = mix_color(
            shade(tint, face_light_factor(&self.theme, vec3(0.0, 1.0, 0.0))),
            white,
            self.theme.highlight_mix + 0.18,
        );
        let left_light = mix_color(
            shade(tint, face_light_factor(&self.theme, vec3(-1.0, 0.0, 0.0))),
            white,
            self.theme.highlight_mix * 0.55,
        );
        let right_dark = shade(tint, self.theme.shadow_scale);
        let bottom_dark = shade(tint, self.theme.shadow_scale * 0.82);

        draw_affine_parallelogram(
            vec3(center.x - hx, center.y + inner_y, front_z),
            vec3(CUBE_SIZE, 0.0, 0.0),
            vec3(0.0, bevel, 0.0),
            None,
            top_light,
        );
        draw_affine_parallelogram(
            vec3(center.x - hx, center.y - hy, front_z),
            vec3(CUBE_SIZE, 0.0, 0.0),
            vec3(0.0, bevel, 0.0),
            None,
            bottom_dark,
        );
        draw_affine_parallelogram(
            vec3(center.x - hx, center.y - inner_y, front_z),
            vec3(bevel, 0.0, 0.0),
            vec3(0.0, inner_y * 2.0, 0.0),
            None,
            left_light,
        );
        draw_affine_parallelogram(
            vec3(center.x + inner_x, center.y - inner_y, front_z),
            vec3(bevel, 0.0, 0.0),
            vec3(0.0, inner_y * 2.0, 0.0),
            None,
            right_dark,
        );

        let front_lit = shade(tint, face_light_factor(&self.theme, vec3(0.0, 0.0, 1.0)));
        let panel = mix_color(front_lit, white, self.theme.highlight_mix * 0.35);
        let panel_z = front_z + 0.004;
        draw_affine_parallelogram(
            vec3(center.x - inner_x, center.y - inner_y, panel_z),
            vec3(inner_x * 2.0, 0.0, 0.0),
            vec3(0.0, inner_y * 2.0, 0.0),
            None,
            panel,
        );
        draw_affine_parallelogram(
            vec3(
                center.x - inner_x + 0.03,
                center.y + inner_y - 0.15,
                panel_z + 0.004,
            ),
            vec3(inner_x * 2.0 - 0.06, 0.0, 0.0),
            vec3(0.0, 0.06, 0.0),
            None,
            with_alpha(white, 0.20),
        );

        let top_face = mix_color(
            shade(tint, face_light_factor(&self.theme, vec3(0.0, 1.0, 0.0))),
            white,
            self.theme.highlight_mix * 0.30,
        );
        draw_affine_parallelogram(
            vec3(
                center.x - inner_x,
                center.y + hy + 0.004,
                center.z + hz - bevel,
            ),
            vec3(inner_x * 2.0, 0.0, 0.0),
            vec3(0.0, 0.0, -(hz - bevel) * 2.0),
            None,
            top_face,
        );

        let right_face = mix_color(
            shade(tint, face_light_factor(&self.theme, vec3(1.0, 0.0, 0.0))),
            white,
            self.theme.highlight_mix * 0.18,
        );
        draw_affine_parallelogram(
            vec3(
                center.x + hx + 0.004,
                center.y - inner_y,
                center.z + hz - bevel,
            ),
            vec3(0.0, inner_y * 2.0, 0.0),
            vec3(0.0, 0.0, -(hz - bevel) * 2.0),
            None,
            right_face,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::{
        CAMERA_BASE_Z, CELL_SIZE, Effects, LINE_BURST_DURATION, MAX_SHAKE_AMPLITUDE,
        SHAKE_DURATION, camera_for_time, cell_center, face_light_factor, ghost_cells,
        is_visible_cell,
    };
    use crate::rules::{ActivePiece, TetrominoKind};
    use crate::theme::Theme;
    use macroquad::prelude::vec3;

    fn close(first: f32, second: f32) -> bool {
        (first - second).abs() < 0.000_1
    }

    #[test]
    fn line_clear_burst_lasts_its_duration_and_clears() {
        let mut effects = Effects::new();
        assert_eq!(effects.burst_strength(), 0.0);
        assert!(effects.burst_rows().is_empty());

        effects.trigger_line_clear(&[17, 18]);
        assert_eq!(effects.burst_rows(), &[17, 18]);
        assert!(close(effects.burst_strength(), 1.0));

        effects.advance(LINE_BURST_DURATION * 0.5);
        assert!(effects.burst_strength() > 0.4 && effects.burst_strength() < 0.6);
        effects.advance(LINE_BURST_DURATION);
        assert_eq!(effects.burst_strength(), 0.0);
        assert!(effects.burst_rows().is_empty());
    }

    #[test]
    fn camera_shake_decays_and_stays_soft() {
        let mut effects = Effects::new();
        assert_eq!(effects.shake_offset(1.0), vec3(0.0, 0.0, 0.0));

        effects.trigger_line_clear(&[19, 18, 17, 16]);
        let peak = effects.shake_amplitude();
        assert!(peak > 0.0 && peak <= MAX_SHAKE_AMPLITUDE);
        let offset = effects.shake_offset(0.37);
        assert!(offset.length() <= MAX_SHAKE_AMPLITUDE * 1.5);
        assert!(offset.x != 0.0 || offset.y != 0.0 || offset.z != 0.0);

        effects.advance(SHAKE_DURATION * 0.5);
        assert!(effects.shake_amplitude() < peak);
        effects.advance(SHAKE_DURATION);
        assert_eq!(effects.shake_amplitude(), 0.0);
        assert_eq!(effects.shake_offset(0.37), vec3(0.0, 0.0, 0.0));
    }

    #[test]
    fn hard_drop_shake_is_weaker_than_line_clear_shake() {
        let mut drop = Effects::new();
        drop.trigger_hard_drop(0);
        assert_eq!(drop.shake_amplitude(), 0.0);
        drop.trigger_hard_drop(18);
        let drop_peak = drop.shake_amplitude();

        let mut clear = Effects::new();
        clear.trigger_line_clear(&[19]);
        assert!(drop_peak > 0.0);
        assert!(drop_peak < clear.shake_amplitude());
        assert!(clear.shake_amplitude() <= 0.25);
    }

    #[test]
    fn cell_center_maps_columns_and_rows_to_world_space() {
        assert!(close(cell_center(0, 0).x, -4.5 * CELL_SIZE));
        assert!(close(cell_center(9, 0).x, 4.5 * CELL_SIZE));
        assert!(close(cell_center(4, 0).x, -0.5 * CELL_SIZE));
        assert!(close(cell_center(0, 0).y, 9.5 * CELL_SIZE));
        assert!(close(cell_center(0, 19).y, -9.5 * CELL_SIZE));
        assert!(close(cell_center(3, 7).z, 0.0));
    }

    #[test]
    fn visible_cells_stay_inside_the_board() {
        assert!(is_visible_cell(0, 0));
        assert!(is_visible_cell(9, 19));
        assert!(!is_visible_cell(-1, 0));
        assert!(!is_visible_cell(10, 0));
        assert!(!is_visible_cell(0, -1));
        assert!(!is_visible_cell(0, 20));
    }

    #[test]
    fn face_lighting_orders_top_front_and_sides() {
        let theme = Theme::default();
        let top = face_light_factor(&theme, vec3(0.0, 1.0, 0.0));
        let front = face_light_factor(&theme, vec3(0.0, 0.0, 1.0));
        let right = face_light_factor(&theme, vec3(1.0, 0.0, 0.0));
        let left = face_light_factor(&theme, vec3(-1.0, 0.0, 0.0));
        let back = face_light_factor(&theme, vec3(0.0, 0.0, -1.0));
        assert!(top > front);
        assert!(front > left);
        assert!(left > right);
        assert!(right > theme.ambient);
        assert!(close(back, theme.ambient));
        assert!(left > 0.0 && top < 2.0);
    }

    #[test]
    fn camera_drifts_subtly_and_frames_the_board() {
        let first = camera_for_time(0.0, 16.0 / 9.0);
        let later = camera_for_time(4.0, 16.0 / 9.0);
        assert!(close(first.up.x, 0.0));
        assert!(close(first.up.y, 1.0));
        assert!(close(first.up.z, 0.0));
        assert!(close(first.target.x, 0.0));
        assert!(close(first.target.y, -1.05));
        assert!(close(first.target.z, 0.0));
        assert!(first.fovy > 0.0);
        assert_eq!(first.aspect, Some(16.0 / 9.0));
        assert!((first.position.z - CAMERA_BASE_Z).abs() < 1.0);
        assert!(first.position.x > 1.5 && first.position.x < 3.7);
        assert!((first.position.x - later.position.x).abs() < 1.2);
        assert!((first.position.z - later.position.z).abs() < 1.0);
        assert!((first.position.y - later.position.y).abs() < 0.8);
    }

    #[test]
    fn narrow_aspect_pulls_the_camera_back() {
        let wide = camera_for_time(0.0, 16.0 / 9.0);
        let narrow = camera_for_time(0.0, 0.6);
        assert_eq!(narrow.aspect, Some(0.6));
        assert!(narrow.position.z > wide.position.z + 5.0);
        assert!(narrow.position.z < 60.0);
    }

    #[test]
    fn ghost_cells_skip_hidden_rows_and_active_overlap() {
        let ghost = ActivePiece {
            kind: TetrominoKind::O,
            rotation: crate::rules::Rotation::Spawn,
            x: 4,
            y: 0,
        };
        let active = ActivePiece {
            kind: TetrominoKind::O,
            rotation: crate::rules::Rotation::Spawn,
            x: 4,
            y: 0,
        };
        assert!(ghost_cells(ghost, Some(active)).is_empty());

        let lowered = ActivePiece { y: 2, ..ghost };
        let cells = ghost_cells(ghost, Some(lowered));
        assert_eq!(cells.len(), 4);
        assert!(cells.iter().all(|cell| is_visible_cell(cell.0, cell.1)));

        let above = ActivePiece {
            kind: TetrominoKind::O,
            rotation: crate::rules::Rotation::Spawn,
            x: 0,
            y: -1,
        };
        let visible = ghost_cells(above, None);
        assert_eq!(visible.len(), 2);
        assert!(visible.iter().all(|cell| cell.1 >= 0));
    }
}
