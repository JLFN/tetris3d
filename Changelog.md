# Changelog

All notable changes to this project are documented in this file.

The format is based on Keep a Changelog and this project follows semantic
versioning.

## Unreleased

## 0.2.1 - 2026-12-26

### Fixed

- Corrected font8x8 glyph bit order so bitmap text is not horizontally mirrored.

## 0.2.0 - 2026-12-26

### Added

- JSON-backed English and Swedish interface catalogs in `locales/`.
- English as the default language and an F1 runtime language toggle.
- Localized level names, menus, HUD labels, overlays, and formatted messages.
- SHA-256 authenticity checks and schema validation for external catalogs.
- An explicit deny.toml license, source, and advisory policy.

### Changed

- Replaced macroquad with a winit event loop and softbuffer presentation of an
  owned CPU canvas, including bitmap text and software 3D projection.
- Converted the HUD, menus, previews, and overlays to the same canvas API.
- Removed account-specific repository metadata and replaced machine-specific
  paths with placeholders for public distribution.

### Fixed

- Delegated gameplay locking to Board::lock_piece so mixed above-board pieces
  enter GameOver instead of being truncated.
- Added the release QA gate and fresh PASS evidence for the locking fix.

### Security

- Documented the remaining ttf-parser advisory and the explicit license policy
  for the new dependency graph; no advisory was ignored.

## 0.1.0 - 2026-12-19

### Added

- Ten-column by twenty-row Tetris rules engine with SRS rotation, wall kicks,
  lock delay with bounded resets, and full-row clearing.
- Deterministic seven-bag piece queue, hold slot, ghost landing piece, soft
  drop, hard drop, and line-clear scoring.
- Ten-level campaign with per-level line goals, gravity and soft-drop speed
  curves, progression unlocks, pause, restart, game-over, and victory states.
- Level-select screen with locked and unlocked level cards and ten named
  palettes.
- 3D renderer with beveled lit cubes, ghost cubes, framed well, layered
  backdrop, pedestal, floor, and gentle camera drift.
- Screen-space HUD for score, level, lines and goal progress, three-piece
  next preview, hold preview, title screen, overlays, and controls footer.
- Line-clear bursts, sparks, streaks, and decaying camera shake on hard drops
  and clears.
- Canonical Linux, macOS, and Windows build scripts with a release probe
  environment variable.
- Documentation for setup, architecture, verification, security, and agent
  workflows.
- Integration tests for the public rules API, gameplay engine, and release
  level invariants.

### Security

- Recorded the OSV dependency scan snapshot for 38 locked packages. Two
  advisories without fixed versions (macroquad soundness and unmaintained
  ttf-parser) are documented as accepted low risks for this offline desktop
  game in docs/security.md.
