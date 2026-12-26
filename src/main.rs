//! Tetris 3D desktop entry point.
//!
//! Runs a winit event loop and presents an owned CPU canvas through softbuffer.
//! The rules-backed [`Game`] state machine remains independent of windowing and
//! graphics dependencies. `TETRIS3D_PROBE_MS` requests an automatic exit after
//! that many milliseconds for launch probes.

use std::collections::HashSet;
use std::error::Error;
use std::num::NonZeroU32;
use std::rc::Rc;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use softbuffer::{Context, Surface};
use tetris3d::graphics::Canvas;
use tetris3d::render::{Effects, Renderer};
use tetris3d::theme::Theme;
use tetris3d::ui;
use tetris3d::{BOARD_HEIGHT, BOARD_WIDTH, Game, GamePhase, I18n};
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop, OwnedDisplayHandle};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{Window, WindowId};

/// Environment variable naming an optional auto-exit delay in milliseconds.
const PROBE_MS_ENV: &str = "TETRIS3D_PROBE_MS";

type Display = OwnedDisplayHandle;
type WindowSurface = Surface<Display, Rc<Window>>;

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

struct App {
    context: Context<Display>,
    window: Option<Rc<Window>>,
    surface: Option<WindowSurface>,
    game: Game,
    renderer: Renderer,
    effects: Effects,
    i18n: I18n,
    pressed: HashSet<KeyCode>,
    started: Instant,
    last_frame: Instant,
    probe_ms: Option<f64>,
}

impl App {
    fn new(context: Context<Display>) -> Self {
        let now = Instant::now();
        let probe_ms = std::env::var(PROBE_MS_ENV)
            .ok()
            .and_then(|value| value.parse::<f64>().ok());
        Self {
            context,
            window: None,
            surface: None,
            game: Game::new(seed_from_clock()),
            renderer: Renderer::new(Theme::default()),
            effects: Effects::new(),
            i18n: I18n::load(),
            pressed: HashSet::new(),
            started: now,
            last_frame: now,
            probe_ms,
        }
    }

    fn probe_expired(&self) -> bool {
        self.probe_ms
            .is_some_and(|limit| self.started.elapsed().as_secs_f64() * 1000.0 >= limit)
    }

    fn create_window(&mut self, event_loop: &ActiveEventLoop) {
        if let Some(window) = &self.window {
            window.request_redraw();
            return;
        }

        let attributes = Window::default_attributes()
            .with_title(self.i18n.text("window_title"))
            .with_inner_size(LogicalSize::new(1280.0, 900.0))
            .with_resizable(true);
        let window = match event_loop.create_window(attributes) {
            Ok(window) => Rc::new(window),
            Err(error) => {
                eprintln!("could not create the game window: {error}");
                event_loop.exit();
                return;
            }
        };
        let surface = match Surface::new(&self.context, Rc::clone(&window)) {
            Ok(surface) => surface,
            Err(error) => {
                eprintln!("could not create the software surface: {error}");
                event_loop.exit();
                return;
            }
        };
        self.window = Some(window);
        self.surface = Some(surface);
    }

    fn handle_key_press(&mut self, code: KeyCode) {
        if code == KeyCode::F1 {
            self.i18n.toggle_language();
            return;
        }

        match self.game.phase() {
            GamePhase::Title => match code {
                KeyCode::Enter | KeyCode::NumpadEnter => {
                    self.game.start_run(1);
                }
                KeyCode::KeyL => {
                    self.game.open_level_select();
                }
                _ => {}
            },
            GamePhase::LevelSelect => match code {
                KeyCode::ArrowUp => {
                    self.game.level_select_step(-1);
                }
                KeyCode::ArrowDown => {
                    self.game.level_select_step(1);
                }
                KeyCode::Enter | KeyCode::NumpadEnter => {
                    self.game.confirm_level_select();
                }
                _ => {}
            },
            GamePhase::Playing => match code {
                KeyCode::ArrowLeft => {
                    self.game.move_left();
                }
                KeyCode::ArrowRight => {
                    self.game.move_right();
                }
                KeyCode::ArrowUp | KeyCode::KeyX => {
                    self.game.rotate_clockwise();
                }
                KeyCode::KeyZ => {
                    self.game.rotate_counter_clockwise();
                }
                KeyCode::ArrowDown => {
                    self.game.soft_drop_step();
                }
                KeyCode::Space => {
                    let rows = full_rows_with_ghost(&self.game);
                    let lines_before = self.game.lines_total();
                    let distance = self.game.hard_drop();
                    if distance > 0 {
                        self.effects.trigger_hard_drop(distance);
                    }
                    if self.game.lines_total() > lines_before {
                        self.effects.trigger_line_clear(&rows);
                    }
                }
                KeyCode::KeyC => {
                    self.game.hold_piece();
                }
                KeyCode::KeyP | KeyCode::Escape => {
                    self.game.toggle_pause();
                }
                KeyCode::KeyR => {
                    self.game.restart();
                }
                _ => {}
            },
            GamePhase::Paused => match code {
                KeyCode::KeyP | KeyCode::Escape | KeyCode::Enter | KeyCode::NumpadEnter => {
                    self.game.toggle_pause();
                }
                KeyCode::KeyR => {
                    self.game.restart();
                }
                _ => {}
            },
            GamePhase::LevelClear => match code {
                KeyCode::Enter | KeyCode::NumpadEnter | KeyCode::Space => {
                    self.game.advance_from_level_clear();
                }
                _ => {}
            },
            GamePhase::GameOver | GamePhase::Victory => match code {
                KeyCode::KeyR | KeyCode::Enter | KeyCode::NumpadEnter => {
                    self.game.restart();
                }
                _ => {}
            },
        }
    }

    fn draw_frame(&mut self) -> Result<(), softbuffer::SoftBufferError> {
        let Some(window) = self.window.as_ref().map(Rc::clone) else {
            return Ok(());
        };
        let size = window.inner_size();
        let Some(width) = NonZeroU32::new(size.width) else {
            return Ok(());
        };
        let Some(height) = NonZeroU32::new(size.height) else {
            return Ok(());
        };

        let now = Instant::now();
        let dt_ms = (now.duration_since(self.last_frame).as_secs_f64() * 1000.0).clamp(0.0, 100.0);
        self.last_frame = now;
        let soft_drop = self.pressed.contains(&KeyCode::ArrowDown);
        self.game.update(dt_ms as f32, soft_drop);
        self.effects.advance((dt_ms / 1000.0) as f32);

        let elapsed = self.started.elapsed().as_secs_f32();
        let mut canvas = Canvas::new(size.width as usize, size.height as usize);
        self.renderer
            .draw(&mut canvas, &self.game, elapsed, &self.effects);
        ui::draw(&mut canvas, &self.game, elapsed, &self.i18n);

        let Some(surface) = self.surface.as_mut() else {
            return Ok(());
        };
        surface.resize(width, height)?;
        let mut buffer = surface.buffer_mut()?;
        for (pixel, color) in buffer.iter_mut().zip(canvas.pixels()) {
            *pixel = *color;
        }
        window.pre_present_notify();
        buffer.present()
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        self.create_window(event_loop);
    }

    fn suspended(&mut self, _event_loop: &ActiveEventLoop) {
        self.surface = None;
        self.window = None;
        self.pressed.clear();
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: WindowId,
        event: WindowEvent,
    ) {
        let Some(window) = self.window.as_ref().map(Rc::clone) else {
            return;
        };
        if window.id() != window_id {
            return;
        }

        match event {
            WindowEvent::CloseRequested | WindowEvent::Destroyed => event_loop.exit(),
            WindowEvent::Focused(false) => {
                self.pressed.clear();
            }
            WindowEvent::KeyboardInput { event, .. } => {
                let PhysicalKey::Code(code) = event.physical_key else {
                    return;
                };
                match event.state {
                    ElementState::Pressed => {
                        self.pressed.insert(code);
                        if !event.repeat {
                            self.handle_key_press(code);
                        }
                    }
                    ElementState::Released => {
                        self.pressed.remove(&code);
                    }
                }
            }
            WindowEvent::RedrawRequested => {
                if let Err(error) = self.draw_frame() {
                    eprintln!("could not present a frame: {error}");
                    event_loop.exit();
                }
            }
            WindowEvent::Resized(_) => window.request_redraw(),
            _ => {}
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        if self.probe_expired() {
            event_loop.exit();
            return;
        }
        event_loop.set_control_flow(ControlFlow::Poll);
        if let Some(window) = &self.window {
            window.request_redraw();
        }
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let event_loop = EventLoop::new()?;
    let context = Context::new(event_loop.owned_display_handle())?;
    let mut app = App::new(context);
    event_loop.run_app(&mut app)?;
    Ok(())
}
