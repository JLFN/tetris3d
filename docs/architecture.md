# Architecture

## Overview

The crate is split into a rendering-independent library and a thin desktop
binary. The board uses screen coordinates: x grows to the right from 0 to 9,
y grows downward from 0 to 19, and negative y values above the visible board
are valid spawn space.

## Modules

### src/rules.rs

Defines BOARD_WIDTH, BOARD_HEIGHT, TetrominoKind, Rotation,
RotationDirection, ActivePiece, Board, and LockError. Shapes are generated
from base spawn cells by the clockwise frame transform (x, y) -> (size - 1 -
y, x). SRS kick tables for JLSTZ and I pieces are stored in board
coordinates. Board handles collision queries, locking, row-full checks, and
downward compaction on clear.

### src/game.rs

Defines Game, GamePhase, LevelSpec, PieceQueue, scoring constants, and the
ten-level table. PieceQueue uses SplitMix64 with Fisher-Yates shuffling so
each bag of seven contains every tetromino once and a seed reproduces a
sequence.

Game is a deterministic state machine. It tracks the board, active piece,
queue, hold slot, hold permission, score, total lines, per-level lines,
unlocked and selected level, timers, grounded resets, and last clear count.
Input methods perform movement, rotation, soft drop, hard drop, hold, pause,
restart, level selection, and phase transitions. Game::update advances
gravity, lock delay, and continuous soft drop from an elapsed millisecond
delta.

Level progression uses the explicit LEVEL_SPECS table:

| Level | Goal lines | Gravity ms | Soft drop ms |
| --- | --- | --- | --- |
| 1 | 5 | 800 | 80 |
| 2 | 10 | 700 | 70 |
| 3 | 15 | 610 | 60 |
| 4 | 20 | 530 | 50 |
| 5 | 25 | 460 | 45 |
| 6 | 30 | 390 | 39 |
| 7 | 35 | 320 | 32 |
| 8 | 40 | 250 | 25 |
| 9 | 45 | 180 | 20 |
| 10 | 50 | 110 | 15 |

Scoring follows guideline values: single 100, double 300, triple 500, tetris
800, multiplied by the current level. Soft drop awards 1 point per cell and
hard drop awards 2 points per cell. Lock delay is 500 ms with at most 15
move resets while grounded.

### src/theme.rs

Defines Theme with palette and lighting fields, ten distinct LevelPalette
entries with localization keys, level_name, Theme::for_level, and color
helpers shade, mix_color, and with_alpha. Display names are resolved from the
JSON catalogs. Piece colors and lighting parameters stay
consistent across levels while backdrop, frame, well, floor, pedestal, and
accent colors change.

### src/graphics.rs

Defines the safe CPU drawing primitives used by the desktop renderer. Canvas
owns a row-major 0RGB framebuffer and provides clipped rectangles, lines,
polygons, alpha blending, and font8x8 bitmap text. Glyph bits are consumed
least-significant-bit first, matching font8x8's documented convention.
Camera3D and project_point provide perspective projection without a GPU
context. glam supplies the vector math, and softbuffer consumes the resulting
0RGB pixels.

### src/render.rs

Defines Effects and Renderer plus camera, lighting, and cell-coordinate
helpers. Effects tracks line-clear burst rows and a bounded decaying shake
amplitude for hard drops and clears. Renderer::draw selects the active
level palette, applies the shake offset to the camera, and projects the
backdrop, floor, architecture, pedestal, well, grid, frame, board cubes,
ghost cubes, active piece, and burst effects into the Canvas.

The camera is a perspective Camera3D with a 42 degree field of view, a fixed
look target, aspect-dependent distance, and small sinusoidal drift. Cube
faces receive ambient, key, and fill contributions and are drawn as shaded
boxes with bevel highlights.

### src/i18n.rs

Loads JSON catalogs from `locales/en.json` and `locales/sv.json`, with embedded
fallbacks and English as the default. Embedded catalogs are the trust anchor:
external files are accepted only when their SHA-256 hash and key set match the
trusted catalog. `I18n` provides localized text, named placeholder formatting,
level names, and runtime language switching. The UI never owns language state;
the desktop loop passes the selected catalog to the renderer.

### src/ui.rs

Draws all screen-space elements into the same Canvas after the 3D scene:
the score, level, lines, and hold panels on the left; the three-slot next
queue on the right; the controls footer; the title screen; the ten-level
selection screen; and modal overlays for pause, level clear, game over, and
victory. Public helpers preview_cells, format_score, and goal_progress are
unit tested.

### src/main.rs

Creates a winit window from the selected JSON catalog, seeds the queue from
the system clock, maps physical keyboard input to Game methods, handles the
F1 language toggle, tracks held keys, triggers effects on hard drops and line
clears, advances effects, draws the scene and localized UI into a Canvas, and
presents the pixels through softbuffer. It ends after TETRIS3D_PROBE_MS when
that environment variable is set.

## Frame flow

Each frame handles keyboard input for the current GamePhase, snapshots
full board rows plus ghost landing cells, advances Game::update with a
clamped delta, triggers a line-clear effect when the line total rises,
advances effect timers, draws the 3D scene with Renderer::draw, draws the UI
with ui::draw and the selected I18n value, then presents the Canvas through
softbuffer in response to winit redraw events.

## State flow

Title offers start campaign (Enter) or level select (L). F1 toggles English
and Swedish in every phase without changing game state. LevelSelect changes
selection with Up and Down and confirms with Enter. Playing handles movement,
rotation, drop, hold, pause, and restart. Clearing a level goal enters
LevelClear, which advances to the next level or to Victory after level ten.
Blocked spawns or locks above the board enter GameOver. Pause freezes
updates until resumed or restarted.
