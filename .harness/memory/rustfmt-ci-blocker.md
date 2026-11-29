## Known Issue: Rust fmt / CI formatting blocker (local environment)

**Fact:** The local Linux environment has `rustc`/`cargo` (v1.100.0) installed but `rustfmt` is NOT available (`cargo fmt --all` fails with "Could not run rustfmt"). CI (`Preflight Gates & Path Filter` job in `build-installers.yml`) runs `cargo fmt --all -- --check` and fails on any formatting deviation.

**Impact:** Cannot run `cargo fmt --all` locally to fix formatting before pushing. CI PR #1 fails at `cargo xtask review` → "Rust formatting check failed; run `cargo fmt --all`." All tests pass (21 passed), clippy passes — only formatting blocks.

**Fix when available:** Run `cargo fmt --all` in a real environment with rustfmt installed, then commit and re-push. The Preflight Gates job will pass and Windows/Android builds will proceed.

**Related:** The build-installers workflow's Preflight Gates job runs `cargo test -p parchment-xtask` (passes), `cargo xtask review` (fails on fmt only), then `cargo xtask ci plan installers` (skipped due to fmt failure).

**Workaround for now:** Manually keep line lengths ≤100 chars (rustfmt.toml `max_width = 100`). All new files in `crates/parchment-coding/` were hand-formatted to comply.

**Status:** BLOCKED locally; will self-resolve in CI environment with rustfmt.

## RESOLVED: CI is green on main (commit 300bce4)

**Build Android APK workflow: SUCCESS** (run 45882420060)
- Preflight Gates & Path Filter: success
- All other jobs skipped (path filter correctly detected Rust-only changes)

### What was fixed (commits on main):
1. `15e6872` — Fixed 60+ compile errors: storage match arms, serde derive, borrow-checker (clone before persist), missing `task` bindings in TDD turns, FileDiff/PatchReview status access, ci.rs `p == s` comparison
2. `f2e0bfa` — Added missing `parchment-intel` crate (was only on feature branch, never merged)
3. `300bce4` — Applied rustfmt to `parchment-coding/src/lib.rs`

### Verification for local agent:
```bash
cargo check -p parchment-coding
cargo check -p parchment-storage
cargo check -p parchment-intel
cargo test -p parchment-coding
cargo clippy --workspace --exclude parchment-desktop --all-targets -- -D warnings
cargo fmt --all -- --check
```

### Remaining work (Phase 1+):
- Phase 1: Rebrand is done (commit 6ecab3c on main)
- Phase 2-6: Coding engine code exists but needs full build/test verification on Windows/Android
- Windows .exe and Android APK builds not yet verified (need real device/emulator)
- LSP/code intelligence Phase 5b: `parchment-intel` crate exists but tree-sitter feature not yet enabled
