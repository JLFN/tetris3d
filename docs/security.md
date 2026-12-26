# Security and Dependency Scan

## Snapshot

- Tool: osv-mcp 1.4.1 through the native CLI, no MCP server loaded.
- Scan command: `osv-mcp map-dependencies --path "<project-root>"`.
- Scan time: 2026-12-26T14:08:07Z.
- Manifests scanned: 1 (Cargo.lock).
- Packages scanned: 209.
- Vulnerable packages: 1.
- Machine-readable evidence pack: docs/osv-evidence.json. The project path in
  the exported pack is replaced with the placeholder `<project-root>`.
- Phase 9 replaced macroquad and fontdue with winit, softbuffer, font8x8,
  and glam. The previous macroquad advisory is no longer in the dependency
  graph. The remaining ttf-parser advisory is still present through the
  winit/ab_glyph dependency chain.
- deny.toml explicitly allows the observed license identifiers, including
  BSD-2-Clause, BSD-3-Clause, ISC, and Unicode-3.0. It does not ignore any
  advisory. License, source, and ban checks pass; the complete cargo-deny
  check still reports the ttf-parser advisory below.

## Findings

### RUSTSEC-2026-0192: ttf-parser unmaintained

- Package: ttf-parser 0.25.1, a transitive dependency through ab_glyph and
  winit's platform dependencies.
- Details: the author declared the crate unmaintained. No fixed version is
  available. The advisory suggests skrifa as an actively maintained parser.
- Advisory reference: https://rustsec.org/advisories/RUSTSEC-2026-0192.html.
- Risk ranking: `osv-mcp rank-risk --advisory-id RUSTSEC-2026-0192
  --direct-dependency false` returned priority low, risk score 2.5, direct
  dependency false, internet exposed false, and known exploit false.
- Patch plan: `osv-mcp patch-plan --advisory-id RUSTSEC-2026-0192 --package
  ttf-parser --current-version 0.25.1` returned `fixed_version: null`.
- Decision: accepted risk for this offline local desktop game. The game does
  not load untrusted fonts or plugins, and its interface uses the embedded
  font8x8 bitmap font. The dependency remains in winit's platform chain, so
  it must be re-scanned after every lockfile change rather than hidden with
  an advisory ignore.

## Procedure for future changes

1. Run `osv-mcp map-dependencies --path "<project-root>"` before every release
   build and push, and after any lockfile change.
2. Read each finding with `osv-mcp get-advisory --id <id>`, rank it with
   `osv-mcp rank-risk`, and inspect `osv-mcp patch-plan`.
3. Apply a fixed version when one exists and re-scan. When no fixed version
   exists, record the accepted risk here and proceed.
4. Refresh docs/osv-evidence.json with `osv-mcp export-evidence --path
   "<project-root>"` and keep the project path placeholder in committed
   copies.
