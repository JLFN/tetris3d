# tetris3d — 3D Tetris with ten progressive levels

[![github](https://img.shields.io/badge/github-JLFN_tetris3d-blue)](https://github.com/JLFN/tetris3d)
[![license](https://img.shields.io/badge/license-MIT-green)](LICENSE)

Tetris 3D is a native desktop Tetris game written in Rust with winit and softbuffer. It
plays on the classic ten-column by twenty-row board and presents it as a lit
3D scene with beveled cubes, a framed well, a ghost landing preview, and a
studio-style camera with subtle motion.

The campaign has ten progressive levels, each with its own name, color
palette, line goal, and gravity curve. The game includes SRS rotation with
wall kicks, a deterministic seven-bag queue, a hold slot, soft and hard drop
scoring, line-clear bursts, soft camera shake, and complete menu and overlay
screens.

## Features

- Classic 10x20 Tetris rules with SRS wall kicks and a 500 ms lock delay with
  bounded move resets.
- Ten campaign levels from MIDNIGHT ARCADE to PRISM SINGULARITY with
  increasing goals and faster gravity.
- Distinct per-level palettes for the backdrop, frame, well, floor, pedestal,
  and glow accents.
- Three-piece next preview and a hold slot that dims after use.
- Score, level, and lines HUD panels with a level goal progress bar.
- Title screen, ten-level selection screen, pause overlay, level-clear
  overlay, game-over overlay, and victory overlay.
- Rendered 3D board with shaded beveled cubes, ghost landing cubes, grid
  lines, layered backdrop, and a gently drifting perspective camera.
- Line-clear burst beams, streaks, sparks, and bounded camera shake on hard
  drops and clears.
- Deterministic game state and a rendering-independent library API covered by
  unit and integration tests.
- JSON-backed English and Swedish localization in `locales/`, with English as
  the default, F1 switching languages at runtime, and SHA-256 verification of
  external catalogs against the embedded trusted catalogs.
- No unsafe code in the crate; production lints deny unwrap and expect.

## Controls

| Key | Action |
| --- | --- |
| Left / Right | Move the active piece one column |
| Up / X | Rotate clockwise |
| Z | Rotate counter-clockwise |
| Down | Soft drop; hold for continuous soft drop |
| Space | Hard drop and lock |
| C | Hold or swap the active piece |
| P / Escape | Pause or resume |
| R | Restart the current level or run |
| Enter | Confirm menus, start a run, advance after a clear, restart after game over or victory |
| L | Open level select from the title screen |
| F1 | Toggle English and Swedish |

On the level-select screen, Up and Down move the selection and Enter starts
the highlighted unlocked level. Interface text is loaded from the JSON files
in `locales/`; English is the default and F1 changes the language for the
current session.

## Ten levels

| Level | Name | Goal lines | Gravity ms | Soft drop ms |
| --- | --- | --- | --- | --- |
| 1 | MIDNIGHT ARCADE | 5 | 800 | 80 |
| 2 | NEON HARBOR | 10 | 700 | 70 |
| 3 | EMBER FOUNDRY | 15 | 610 | 60 |
| 4 | VERDANT CIRCUIT | 20 | 530 | 50 |
| 5 | SOLAR FLUX | 25 | 460 | 45 |
| 6 | VIOLET NEBULA | 30 | 390 | 39 |
| 7 | GLACIER RIFT | 35 | 320 | 32 |
| 8 | CRIMSON CORE | 40 | 250 | 25 |
| 9 | GOLDEN SPIRE | 45 | 180 | 20 |
| 10 | PRISM SINGULARITY | 50 | 110 | 15 |

Clearing the goal on level ten completes the campaign and opens the victory
overlay. Each completed level unlocks the next one for direct selection.

## Installation

The project requires Rust 1.100 or newer and a desktop environment supported
by winit and softbuffer, such as X11 or Wayland on Linux. From the project root:

```bash
bash build/linux/build.sh -p "$PWD"
./bin/tetris3d
```

The canonical builder compiles the release binary into bin/tetris3d and
removes target/. macOS and Windows scripts live under build/macos and
build/windows. For iterative development, `cargo run --release --offline` is
also available and keeps the incremental build cache.

Set TETRIS3D_PROBE_MS to a number of milliseconds to run a self-terminating
launch probe:

```bash
TETRIS3D_PROBE_MS=1500 ./bin/tetris3d
```

See docs/setup.md for prerequisites and troubleshooting.

## Architecture

The library crate is independent of the window and input loop:

- src/rules.rs owns the board, tetromino shapes, SRS kick tables, collision
  checks, locking, and row clearing.
- src/game.rs owns the gameplay state machine: seven-bag queue, hold slot,
  gravity and lock delay, scoring, level table, progression, pause, restart,
  level select, and all game phases.
- src/graphics.rs provides the safe CPU canvas, bitmap text, colors, and
  camera projection used by the software renderer.
- src/render.rs draws the 3D scene from a Game snapshot and an Effects value.
  It owns the camera, lighting, beveled cubes, ghost cubes, line bursts, and
  decaying shake.
- src/theme.rs defines the Theme palette, the ten level palettes, and color
  shading helpers. Level display names are resolved through the JSON catalogs.
- src/i18n.rs loads English and Swedish JSON catalogs, provides fallback text,
  and owns the selected language for the desktop loop.
- src/ui.rs draws the screen-space HUD, previews, menus, and overlays into the
  same canvas using the selected localization.
- src/main.rs wires winit keyboard input, the frame loop, effects, and
  softbuffer presentation.
- src/lib.rs re-exports the public rules and game API.

See docs/architecture.md for the full module and state-flow description.

## Testing

```bash
cargo fmt --check
cargo clippy --offline --all-targets --all-features -- -D warnings
cargo test --offline
```

The suite covers SRS rotation and kicks, collision and row clearing, the
seven-bag queue, hold and ghost behavior, scoring, all ten level goals,
progression to victory, game-over paths, pause and restart, level select,
level palettes, preview helpers, effects, and rendering helpers.

Earlier live X11 checks and the Phase 9 launch-probe limitation are recorded
in docs/verification.md. The dependency scan snapshot and accepted risks are
in docs/security.md.

## Live verification

![Title screen](docs/screenshots/title.png)

![Gameplay HUD and 3D board](docs/screenshots/gameplay.png)

## Project layout

```text
Cargo.toml, Cargo.lock     Package manifest and pinned dependency graph
deny.toml                  Explicit cargo-deny license, source, and advisory policy
src/                       Library rules, game, i18n, theme, renderer, UI, and binary
locales/                   English and Swedish JSON interface catalogs
tests/                     Integration tests for rules, game, i18n, and release
build/                     Embedded canonical builder for Linux, macOS, Windows
docs/                      Setup, architecture, verification, security, screenshots
skills/tetris3d/SKILL.md   Agent workflow for building, running, and validating
AGENTS.md                  Repository pointers for agents
Changelog.md               Release history in Keep a Changelog format
LICENSE                    MIT license
```

## Documentation

- docs/setup.md: building, running, controls, and troubleshooting.
- docs/architecture.md: module boundaries, rules, and rendering pipeline.
- docs/verification.md: test, scan, build, and live X11 verification record.
- docs/security.md: OSV scan snapshot and accepted risks.
- skills/tetris3d/SKILL.md: agent-facing build, test, and live-check guide.

## Known limitations

- Hold and next previews are drawn as 2D mini-block widgets rather than
  separate 3D scenes.
- Line-clear burst rows are derived from full board rows plus ghost landing
  cells in src/main.rs because the public game API does not expose a cleared
  row list.
- One dependency advisory remains in the updated lockfile; it is documented
  as an accepted low risk in docs/security.md. The macroquad advisory is no
  longer present because macroquad was removed.
- The crate is published as a public GitHub repository; no crates.io release
  has been made.

## License

Licensed under the MIT License. See LICENSE.
