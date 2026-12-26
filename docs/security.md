# Security and Dependency Scan

## Snapshot

- Tool: osv-mcp 1.4.1 through the native CLI, no MCP server loaded.
- Scan command: `osv-mcp map-dependencies --path "<project-root>"`.
- Scan time: 2026-12-26T12:59:26Z.
- Manifests scanned: 1 (Cargo.lock).
- Packages scanned: 57.
- Vulnerable packages: 2.
- Machine-readable evidence pack: docs/osv-evidence.json. The project path in
  the exported pack is replaced with the placeholder `<project-root>`.
- The localization change added serde_json 1.0.157. An explicit advisory
  search found RUSTSEC-2026-0649, RUSTSEC-2026-0650, and RUSTSEC-2026-0659;
  their affected ranges end at fixed versions 1.0.157 or 1.0.156, so the
  locked version is outside those ranges. The batch scan still reports only
  the two pre-existing findings below.
- Catalog authenticity uses embedded SHA-256 hashes for the trusted English
  and Swedish JSON files. External files are accepted only when their bytes
  match those hashes and their key sets match the trusted schema. The added
  sha2 0.10.9 dependency was checked with OSV; its listed advisory affects
  versions before 0.9.8, so it does not apply to 0.10.9.
- deny.toml explicitly allows the observed 0BSD, Apache-2.0, MIT, Unlicense,
  and Zlib licenses and denies unknown registries and Git sources. It does
  not ignore either advisory. The complete cargo deny check still fails on
  the two upstream advisories; replacing macroquad/fontdue/ttf-parser is a
  separate renderer migration, not a version bump.

## Findings

### RUSTSEC-2025-0035: macroquad multiple soundness issues

- Package: macroquad 0.4.16 (direct dependency).
- Details: the advisory reports soundness issues from pervasive use of mutable
  statics, allowing use-after-free in safe code. No fixed version is available.
- Advisory reference: https://rustsec.org/advisories/RUSTSEC-2025-0035.html.
- Risk ranking: `osv-mcp rank-risk --advisory-id RUSTSEC-2025-0035
  --internet-exposed false` returned priority low, risk score 3.5, direct
  dependency true, internet exposed false, known exploit false.
- Patch plan: `osv-mcp patch-plan --advisory-id RUSTSEC-2025-0035 --package
  macroquad --current-version 0.4.16` returned `fixed_version: null`.
- Decision: accepted risk, no upgrade exists. This game vendors no untrusted
  plugins or network input and uses macroquad only for local desktop window,
  input, and OpenGL rendering on a trusted machine. The Tetris rules engine is
  in this crate with `unsafe_code = "forbid"`; macroquad remains the only
  reason the risk exists. Re-check the advisory on each dependency update.

### RUSTSEC-2026-0192: ttf-parser unmaintained

- Package: ttf-parser 0.25.1 (transitive dependency through macroquad and
  fontdue).
- Details: the author declared the crate unmaintained. No fixed version is
  available. The advisory suggests skrifa as an actively maintained parser.
- Advisory reference: https://rustsec.org/advisories/RUSTSEC-2026-0192.html.
- Risk ranking: `osv-mcp rank-risk --advisory-id RUSTSEC-2026-0192
  --direct-dependency false --internet-exposed false` returned priority low,
  risk score 2.5, direct dependency false, internet exposed false, known
  exploit false.
- Patch plan: `osv-mcp patch-plan --advisory-id RUSTSEC-2026-0192 --package
  ttf-parser --current-version 0.25.1` returned `fixed_version: null`.
- Decision: accepted risk. The game uses macroquad's default font only and
  does not load untrusted font files. Replacing ttf-parser requires an
  upstream macroquad/fontdue change outside this crate. Track upstream and
  re-scan when macroquad releases an update.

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
