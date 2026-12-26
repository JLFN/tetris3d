# Release QA report

## Summary

The fresh re-review for QA model mistral-nano and release tag v0.2.0 resolves the previous locking blocker. The verdict is PASS on the recorded automated evidence.

The release-candidate implementation in src/game.rs delegates locking to Board::lock_piece and maps a locking error to GameOver. The contract in src/rules.rs:260-276 rejects negative rows, out-of-bounds cells, and occupied cells without modifying the board. The new regression test in src/game.rs:1274-1293 covers a piece containing both negative-row and visible-row cells, calls the locking path, and verifies GameOver, no active piece, and an unchanged empty board.

## Scope

Reviewed surfaces: ALL NEW SURFACES.

The release candidate includes the locking fix and regression test on top of de923ab34f0e302971450b32651c47e9b72481ca. The earlier range c49a2f3761837bd9d3e714253e33f40480a64d66 through de923ab34f0e302971450b32651c47e9b72481ca remains the release context. The locking implementation and the new test were inspected directly. No source code was edited by this reviewer.

## Verification

- The current diff now uses Board::lock_piece instead of manually writing only visible cells and ignoring Board::set failures. The mixed-row regression test directly exercises that path and checks that the board remains unchanged on rejection.
- The fix session recorded the command cargo fmt && cargo clippy --offline --all-targets --all-features -- -D warnings && cargo test --offline in terminal log 00000017e.log. It exited 0. The output reports 66 library tests, 5 gameplay integration tests, 3 localization tests, 3 release tests, and 4 rules API tests: 81 passed and 0 failed. The new game_over_on_mixed_above_and_visible_lock test is explicitly reported as ok. Doc-tests also passed with 0 tests.
- These are recorded results from the fix session, not commands rerun by this reviewer. The recorded command used cargo fmt rather than cargo fmt --check.
- The current locking diff contains no account names or machine-specific absolute path literals. The earlier deliverable scan and the intentional host-path regular expression exception in docs/verification.md remain unchanged.

## Known limitations

- RUSTSEC-2026-0192 remains for ttf-parser 0.25.1, an unmaintained transitive dependency with no fixed version. It is documented as an accepted low risk; the complete cargo-deny check still reports it, and no advisory was ignored (docs/security.md:30-50 and docs/verification.md:147-153).
- The Phase 9 launch probe failed with XOpenDisplayFailed because X11 authorization was unavailable. No live window, keyboard, or screenshot verification was performed for the CPU renderer; the earlier macroquad screenshots remain historical evidence only (docs/verification.md:154-157).
- The generic QA gate does not enumerate the Rust surfaces in this change and can skip when its base equals HEAD. The ALL NEW SURFACES designation above is therefore intentional.

verdict: overall PASS