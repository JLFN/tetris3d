---
name: tetris3d
description: >
  Build, run, test, and live-validate the Tetris 3D desktop game in this
  repository. Covers the canonical release builder, cargo checks, launch
  probe, keyboard controls, ten-level table, and verification evidence.
argument-hint: "[build|run|test|verify]"
when-to-use: tetris3d, build tetris, run tetris, test tetris, verify tetris, tetris controls, level table, launch probe
user-invocable: true
---

# tetris3d

Use this skill when asked to build, run, test, document, or verify the Tetris
3D desktop game in this repository.

## Canonical build

From the project root:

```bash
bash build/linux/build.sh -p "$PWD"
```

This produces bin/tetris3d and removes target/. For iterative work,
`cargo build --offline` keeps the incremental cache. Run the game with:

```bash
./bin/tetris3d
```

Use `TETRIS3D_PROBE_MS=1500 ./bin/tetris3d` for a self-terminating launch
probe.

## Quality checks

```bash
cargo fmt --check
cargo clippy --offline --all-targets --all-features -- -D warnings
cargo test --offline
cargo audit
cargo deny check
```

The crate denies missing_docs, forbids unsafe_code, and denies unwrap_used and
expect_used in production code. Keep public items documented and avoid unwrap
and expect in library and binary code.

## Dependency scan

Before a release build or push:

```bash
osv-mcp map-dependencies --path "$PWD"
```

Read findings with `osv-mcp get-advisory --id <id>`, rank with
`osv-mcp rank-risk`, check `osv-mcp patch-plan`, and record fixed versions or
accepted risks in docs/security.md. Export the evidence pack with
`osv-mcp export-evidence --path "$PWD"` when the snapshot changes.

## Controls

- Left and Right: move.
- Up or X: clockwise rotation; Z: counter-clockwise rotation.
- Down: soft drop (hold for continuous soft drop).
- Space: hard drop and lock.
- C: hold or swap the active piece.
- P or Escape: pause or resume.
- R: restart the current level or run.
- Enter: confirm menus, advance level clear, restart after game over or victory.
- L: level select from the title screen; Up and Down choose a level.
- F1: toggle English and Swedish using the JSON catalogs in `locales/`.

## Ten levels

The level table lives in src/game.rs as LEVEL_SPECS and the localization keys
live in src/theme.rs as LEVEL_PALETTES. Display names live in locales/en.json
and locales/sv.json. External catalogs must match the embedded SHA-256 hashes
and trusted key sets in src/i18n.rs. Goals rise from 5 to 50 lines in steps of 5; gravity falls
from 800 ms to 110 ms; soft drop falls from 80 ms to 15 ms.

## Live validation

On an X11 display, launch bin/tetris3d, inject keyboard input (for example
Enter to start and Left, Up, Space, C, P to exercise gameplay), and capture
the window with ffmpeg x11grab or a screenshot tool. Read xwininfo for the
client geometry rather than assuming a window position. Confirm the title
screen, level select, gameplay HUD, previews, 3D board, and overlays, then
record the commands and observations in docs/verification.md.

## Source map

- src/rules.rs: board, shapes, SRS rotation, collision, row clear.
- src/game.rs: ten-level state machine, queue, hold, scoring, progression.
- src/theme.rs: level palettes and color helpers.
- src/i18n.rs: JSON catalog loading, fallback text, and language selection.
- locales/: English and Swedish JSON interface catalogs.
- src/render.rs: 3D scene, camera, lighting, effects.
- src/ui.rs: HUD, previews, title, level select, overlays.
- src/graphics.rs: safe CPU canvas, bitmap text, colors, and camera projection.
- src/main.rs: winit event loop, input mapping, and softbuffer presentation.
- docs/architecture.md: detailed design.
- docs/verification.md: recorded verification results.
- docs/security.md: OSV snapshot and accepted risks.
