# Setup Guide

## Prerequisites

- Rust 1.100 or newer with Cargo.
- A desktop environment supported by winit and softbuffer, such as X11 or
  Wayland on Linux, with a working display connection.
- On Linux, a C compiler and pkg-config toolchain. winit and softbuffer use
  the desktop's X11 or Wayland connection; OpenGL is not required for the
  software renderer.

## Build with the canonical builder

From the project root:

```bash
bash build/linux/build.sh -p "$PWD"
```

The script builds the release binary, places it at bin/tetris3d, and removes
target/. On macOS use build/macos/build.sh; on Windows use
build/windows/build.ps1. The shared builder in <builder-root> accepts the same
options.

## Run

```bash
./bin/tetris3d
```

The window opens at 1280 by 900 and is resizable. Keyboard input goes to the
focused window. Rendering uses an owned CPU canvas presented through
softbuffer.

For a headless or automated launch check, set TETRIS3D_PROBE_MS to a
millisecond budget:

```bash
TETRIS3D_PROBE_MS=1500 ./bin/tetris3d
```

The process exits cleanly after the requested elapsed time when a supported
display is available. A display authorization failure is an environment error,
not a successful launch check.

## Controls

- Left and Right: move horizontally.
- Up or X: rotate clockwise.
- Z: rotate counter-clockwise.
- Down: soft drop once; holding Down enables continuous soft drop.
- Space: hard drop to the ghost anchor and lock.
- C: hold the active piece or swap with the held piece, once per lock.
- P or Escape: pause and resume during play.
- R: restart the current level or run.
- Enter: confirm menus, start a campaign, advance from a level clear, and
  restart after game over or victory.
- L: open the level-select screen from the title screen.
- F1: toggle between English and Swedish in any screen.
- Up and Down on the level-select screen: change the selected level.

## Localization

User-facing text is stored in `locales/en.json` and `locales/sv.json`. The
application starts in English. F1 switches between the two JSON catalogs for
the current session. The loader also checks a `locales` directory beside the
executable and uses embedded copies when external files are unavailable or
invalid, so the release binary remains self-contained. External catalogs are
accepted only when their SHA-256 hash and key set match the embedded trusted
catalog. To customize a catalog, update both the JSON file and its trusted hash
in src/i18n.rs; arbitrary external edits are ignored.

## Troubleshooting

- No window appears: confirm the display environment is set and the current
  user can open an X11 or Wayland connection. The probe mode reports a clean
  exit without a display.
- The release binary is missing: rerun the canonical builder; it creates bin/
  and deletes target/ by design.
- Offline builds fail to resolve crates: use the local cargo cache with
  `cargo test --offline` or `CARGO_NET_OFFLINE=true bash build/linux/build.sh
  -p "$PWD"`.
- An advisory appears in a new OSV scan: read docs/security.md and follow the
  patch-or-accept-risk procedure before shipping a release.
