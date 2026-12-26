# Repository Agent Pointers

This project is a Rust and winit/softbuffer 3D Tetris game with ten progressive
levels.

## Session handoff

- The canonical hook-managed handoff is tetris-handoff.md at the project
  root. It is gitignored and refreshed by phase completion commits.
- Follow the phase protocol in that file: execute one phase per turn, commit
  with a Conventional Commits QA report whose final body line is
  `Phase: <id> complete`, and end the turn at the commit.

## Build and checks

- Canonical release build: `bash build/linux/build.sh -p "$PWD"`, producing
  bin/tetris3d and removing target/.
- Iterative build: `cargo build --offline`.
- Gate: `cargo fmt --check`, `cargo clippy --offline --all-targets
  --all-features -- -D warnings`, and `cargo test --offline`.
- Dependency scan before delivery or push: `osv-mcp map-dependencies --path
  "$PWD"`; record findings in docs/security.md.
- Launch probe: `TETRIS3D_PROBE_MS=1500 ./bin/tetris3d`.

## Code map

- src/rules.rs: 10x20 board, tetrominoes, SRS kicks, collision, row clear.
- src/game.rs: gameplay state machine, ten-level table, queue, hold, scoring,
  progression, phase transitions.
- src/theme.rs: level palettes and color helpers.
- src/i18n.rs: JSON-backed English and Swedish catalogs, SHA-256 authenticity checks, loading, and language switching.
- deny.toml: explicit cargo-deny license, source, and advisory policy.
- src/graphics.rs: safe CPU canvas, bitmap text, colors, and camera projection.
- src/render.rs: 3D scene, camera, lighting, effects, and CPU projection.
- src/ui.rs: canvas-based HUD, previews, menus, overlays.
- src/main.rs: winit input mapping and softbuffer frame loop.
- tests/: rules API, gameplay API, and release invariants.

## Constraints

- Keep the game playable on the classic 10x20 board with ten progressive
  levels and 3D presentation.
- No unsafe code; missing_docs is denied; clippy denies unwrap_used and
  expect_used.
- Keep the rules engine independent of rendering and input.
- Documentation lives in README.md, docs/setup.md, docs/architecture.md,
  docs/verification.md, docs/security.md, and skills/tetris3d/SKILL.md.
- Do not commit bin/, target/, graphify outputs, or the handoff file.
