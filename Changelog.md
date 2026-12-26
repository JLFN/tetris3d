# Changelog

All notable changes to this project are documented in this file.

The format is based on Keep a Changelog and this project follows semantic
versioning.

## Unreleased

### Added

- JSON-backed English and Swedish interface catalogs in `locales/`.
- English as the default language and an F1 runtime language toggle.
- Localized level names, menus, HUD labels, overlays, and formatted messages.
- SHA-256 authenticity checks and schema validation for external catalogs.
- An explicit deny.toml license, source, and advisory policy.

### Security

- Documented the remaining macroquad and ttf-parser advisories and the need
  for a renderer migration rather than hiding them with advisory ignores.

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
