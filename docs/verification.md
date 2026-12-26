# Verification Record

This file records the Phase 5 release verification for tetris3d 0.1.0 on
2026-12-19. Commands were run from the project root on the release machine.

## Format, lint, test, and docs

```bash
cargo fmt --check
cargo clippy --offline --all-targets --all-features -- -D warnings
cargo test --offline
RUSTDOCFLAGS='-D warnings' cargo doc --offline --no-deps
```

Results:

- `cargo fmt --check`: exit 0.
- `cargo clippy --offline --all-targets --all-features -- -D warnings`: exit
  0, no warnings.
- `cargo test --offline`: exit 0, 63 tests passed and 0 failed:
  - 52 library unit tests covering rules, game, theme, render, and UI helpers.
  - 5 gameplay integration tests in tests/game.rs.
  - 3 release invariant tests in tests/release.rs.
  - 3 public rules integration tests in tests/rules_api.rs.
  - 0 doc tests.
- `RUSTDOCFLAGS='-D warnings' cargo doc --offline --no-deps`: exit 0,
  documentation generated without warnings.

## Dependency scan

```bash
osv-mcp map-dependencies --path "$PWD"
osv-mcp export-evidence --path "$PWD" > docs/osv-evidence.json
```

Result: 38 packages scanned, 2 findings with no fixed version. Both are
accepted low risks with reasoning in docs/security.md and the sanitized
evidence pack in docs/osv-evidence.json.

## Canonical release build

```bash
CARGO_NET_OFFLINE=true bash build/linux/build.sh -p "$PWD"
```

Result: exit 0 with rustc 1.100.1 and cargo 1.100.1. Release build finished in
2.74 seconds and produced bin/tetris3d (1.6 MiB). The builder removed target/.

Launch probe:

```bash
DISPLAY=:0 TETRIS3D_PROBE_MS=1200 timeout 20 ./bin/tetris3d
```

Result: exit 0 with no panic or error output.

## Live X11 validation

Environment: DISPLAY=:0, 1280x900 game window on an otherwise empty desktop
workspace. The window was focused with wmctrl before key injection, and client
geometry was read with xwininfo before every screenshot because the window
manager can reposition the client. Keys were injected with XTest through a
temporary local helper outside the repository.

Key sequence and observed result:

1. Launch bin/tetris3d: title screen drew TETRIS 3D, the start prompt, the
   level-select hint, the dimmed 3D well, and the controls footer.
2. Key L: level-select screen listed all ten level cards. Level 01 MIDNIGHT
   ARCADE was highlighted as unlocked with goal 5 lines, gravity 800 ms, and
   soft drop 80 ms; levels 02 through 10 displayed LOCKED.
3. Key Enter: level 01 started. The HUD showed score 0000000, level 01/10
   MIDNIGHT ARCADE with 800 MS, lines 000 with goal 0/5 progress bar, empty
   hold slot, and three next previews. The 3D well, frame, grid, active piece,
   and ghost outline rendered.
4. Keys Left, Left, Up, Down, Space: the active piece moved, rotated, soft
   dropped, and hard dropped. Key C swapped the hold slot and the next preview
   advanced. Further Left, Up, Space and Right, Space input locked more pieces
   to the board.
5. Captured gameplay state: score 0000087, four locked tetrominoes in the 3D
   well with lit beveled cubes, an active cyan I piece with ghost cubes, the
   hold preview showing the swapped piece, and the three-piece next queue.
6. Key P: the PAUSED overlay appeared with score 0000087, level 01, lines 0,
   resume and restart instructions, and the level name. The board and HUD
   remained visible behind the dim overlay.

Screenshots:

- docs/screenshots/title.png: title screen over the dimmed 3D scene.
- docs/screenshots/level-select.png: ten-level selection with locked cards.
- docs/screenshots/gameplay.png: HUD, hold and next previews, active piece,
  ghost outline, locked cubes, and the 3D board.
- docs/screenshots/pause.png: pause overlay during gameplay.

Limits of this live check: the interactive run covered title, level select,
active gameplay, scoring updates, hold and next previews, and the pause
overlay. Level-clear, game-over, and victory overlays and full ten-level
progression are verified by the automated unit and integration tests rather
than by a scripted live campaign.

## Host path scan

```bash
grep -rnE '/home/[a-z]|/Users/[A-Za-z]|C:\\Users' \
  --include=*.rs --include=*.toml --include=*.json --include=*.yaml .
```

Result: no matches.

## Security remediation verification

Commands were run from the project root on 2026-12-26 after adding catalog
authenticity checks and deny.toml.

- `cargo fmt --check`: exit 0.
- `cargo clippy --offline --all-targets --all-features -- -D warnings`: exit
  0, no warnings.
- `cargo test --offline`: exit 0, 75 tests passed and 0 failed, including
  trusted-hash, tamper-rejection, schema, and public localization tests.
- `RUSTDOCFLAGS='-D warnings' cargo doc --offline --no-deps`: exit 0.
- `cargo deny check licenses`, `cargo deny check sources`, and
  `cargo deny check bans`: exit 0. The complete `cargo deny check` still
  fails on RUSTSEC-2025-0035 and RUSTSEC-2026-0192; no advisory was ignored.
- `cargo audit`: exit 0 with the same two warnings and no fixed upgrades.
- `osv-mcp map-dependencies --path "$PWD"`: 57 packages scanned and the two
  previously documented findings.
- `CARGO_NET_OFFLINE=true bash build/linux/build.sh -p "$PWD"`: exit 0; the
  canonical builder produced `bin/tetris3d` and removed `target/`.
- `DISPLAY=:0 TETRIS3D_PROBE_MS=1500 timeout 20 ./bin/tetris3d`: exit 101
  because XOpenDisplay could not obtain X11 authorization. This is not a
  passing live probe, and visual verification remains unperformed.

## Phase 9 software-renderer migration

The Phase 9 migration replaces macroquad with a winit event loop, an owned
CPU Canvas, and softbuffer presentation. The following checks were run from
the project root on 2026-12-26:

- `cargo fmt --check`: passed.
- `cargo clippy --offline --all-targets --all-features -- -D warnings`: passed.
- `cargo test --offline`: 83 tests passed and 0 failed, including CPU canvas
  smoke tests for the renderer and the title, level-select, play, and pause UI.
  Exact glyph-orientation and projection-direction regressions are covered.
- `QA_BASE=c49a2f3 QA_MODEL=mistral-nano bash tests/qa-gate.sh`: passed. The
  fresh qa-evidence/qa-report.md ends with `verdict: overall PASS`.
- `RUSTDOCFLAGS='-D warnings' cargo doc --offline --no-deps`: passed.
- `osv-mcp map-dependencies --path <project-root>`: 209 packages scanned and
  one finding, RUSTSEC-2026-0192 in ttf-parser 0.25.1. The finding and its
  accepted-risk reasoning are recorded in docs/security.md.
- `cargo audit`: exited 0 with the same single unmaintained advisory warning.
- `cargo deny check licenses`, `cargo deny check sources`, and
  `cargo deny check bans`: passed after explicitly allowing the newly
  observed license identifiers. The complete cargo-deny check still fails on
  RUSTSEC-2026-0192; no advisory was ignored.
- `CARGO_NET_OFFLINE=true bash build/linux/build.sh -p <project-root>`: passed,
  produced bin/tetris3d, and removed target/.
- `DISPLAY=:0 TETRIS3D_PROBE_MS=1500 timeout 20 ./bin/tetris3d`: failed with
  `XOpenDisplayFailed` because X11 authorization was unavailable. No live
  window, keyboard, or screenshot verification was performed for this
  migration; the earlier macroquad screenshots remain historical evidence.

## Phase 10 bitmap orientation fix

The font8x8 0.3.1 source documents the L glyph with bit zero at the left in
`src/basic.rs:775-786`. The renderer now consumes bits least-significant-bit
first, and the regression test checks the documented pixels explicitly.

The following checks were run from the project root on 2026-12-26:

- `cargo fmt --check`: passed.
- `cargo clippy --offline --all-targets --all-features -- -D warnings`: passed.
- `cargo test --offline`: 83 tests passed and 0 failed.
- `RUSTDOCFLAGS='-D warnings' cargo doc --offline --no-deps`: passed.
- `QA_BASE=c49a2f3 QA_MODEL=mistral-nano bash tests/qa-gate.sh`: passed with
  no new DB functions, API endpoints, or client methods.
- `osv-mcp map-dependencies --path <project-root>`: 209 packages scanned and
  the existing RUSTSEC-2026-0192 finding in ttf-parser 0.25.1. The accepted
  risk remains recorded in docs/security.md.
- `CARGO_NET_OFFLINE=true bash build/linux/build.sh -p <project-root>`: passed,
  produced bin/tetris3d, and removed target/.
- `DISPLAY=:0 TETRIS3D_PROBE_MS=1500 timeout 20 ./bin/tetris3d`: failed with
  `XOpenDisplayFailed` because X11 authorization was unavailable. No live
  window or screenshot verification was performed for this fix.

## Phase 11 v0.2.1 release metadata

The package version in Cargo.toml and Cargo.lock is 0.2.1, and Changelog.md
has a corresponding 0.2.1 section for the bitmap orientation fix.

The following checks were run from the project root on 2026-12-26:

- `cargo fmt --check`: passed.
- `cargo clippy --offline --all-targets --all-features -- -D warnings`: passed.
- `cargo test --offline`: 83 tests passed and 0 failed.
- `osv-mcp map-dependencies --path <project-root>`: 209 packages scanned and
  the existing RUSTSEC-2026-0192 finding in ttf-parser 0.25.1.
- `CARGO_NET_OFFLINE=true bash build/linux/build.sh -p <project-root>`: passed,
  produced bin/tetris3d, and removed target/.

The CPU-rendered title and gameplay images were visually inspected after the
Phase 10 fix. A live X11 launch was not available, so no new live-window
claim is made for v0.2.1.

## Public distribution sanitization

Account-specific repository metadata and badges were removed. Machine-specific
builder and project paths were replaced with placeholders in documentation and
build helpers. A tracked-tree scan found no account names or machine-specific
absolute paths. The host-path expression in the earlier verification section
is a regular expression used by the scan itself, not a path literal.
