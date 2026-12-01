# YL Axiom - Session Handoff

## Repository State
- **Workspace**: `/data/user/0/com.androidharness.app/files/github-projects/yl-axiom-6e3015d2`
- **Branch**: `feat/axiom-coding-foundation` (pushed to remote `origin`)
- **Current HEAD**: `a101c3e999bbbb58c7b01facf3e03778a605f3b9` (matches origin)
- **Status**: All commits pushed. No uncommitted changes except `.harness/` untracked.

## What's Done
- Phase 1: Rebrand Parchment → YL Axiom (78 files changed: strings, window title, Android label, README, docs, installer, CI assets)
- Phase 2: `parchment-coding` crate added with Task/TaskPlan/Subtask/AcceptanceCriterion/Checkpoint/Artifact domain models + SQLite schema v2 + CodingTaskCoordinator
- Phase 4: TDD Red-Green-Refactor loop + hook gates (PostToolUse/Stop) + VerificationEngine + ErrorClassifier/RecoveryEngine
- Phase 5: Patch/diff workflow (PatchStore, FileEditor using parchment-prose diff engine)
- Phase 5b: `parchment-intel` crate with CodeIntelBackend trait + tree-sitter optional backend
- Phase 6: ErrorClassifier/RecoveryEngine with bounded recovery (MAX_REPAttempts=3)

## CI Blocker (Current Block)
**File**: `crates/parchment-xtask/src/ci.rs`
**Lines**: 159 and 349
**Problem**: `String == &str` doesn't compile with `*` deref on both sides.
- Line 159: `SHARED_GRADLE_FILES.iter().any(|s| p.as_str() == *s)` — `p.as_str()` is `&str`, `*s` where `s: &&str` is `&str`, so `&str == &str` should work... BUT `*p == *s` where `p: &String` gives `String` and `*s` where `s: &&str` gives `&str`. `String == &str` DOES work via `String: PartialEq<str>`.
- The actual error is likely at line 159 or 349 where `*p == *s` produces `String == &str` which should compile... but may have been `**p == *s` earlier where `**p` derefs `&String` to `String` then tries `String == &str`... that should ALSO work.
  
**The ACTUAL issue**: The code has `*p == *s` where `p: &String` and `s: &&str`. `*p` = `String`, `*s` = `&str`. `String == &str` works. But if `s` is `&&str`, then `*s` = `str`, not `&str`, causing `String == str` which doesn't work. Wait: `s: &&str`, `*s: &str`, `**s: str`. So `*p == *s` is `String == &str` which works... unless `*s` is actually `str` not `&str`.

Actually from CI error logs: `can't compare str with &str`. So `p.as_str()` returns `&str`, `*s` where `s: &str` (not `&&str`) gives `str`. Then `&str == str` fails.

**FIX**: Use `p == s` where `p: &String` and `s: &str` — `String == &str` works. OR use `p.as_str() == *s` where both are `&str`. But the fix I pushed used `*p == *s` which is `String == &str` — should work but CI is still failing, so something else is wrong.

**Actual fix needed**: 
- Line 159: `SHARED_GRADLE_FILES.iter().any(|s| p.as_str() == s)` where `p: &String` → `p.as_str(): &str`, `s: &&str` → `*s: &str`. So `&str == &str` works.
- OR: `p == s` directly where `p: &String` → `&String`, `s: &&str` → `&str`, so `&String == &str` works via `String: PartialEq<str>`.

## Pending CI Status
- `build-android.yml` workflow: Rust Core (clippy, tests) failing on `parchment-xtask/src/ci.rs`
- `quality-signals.yml`: failing on same issue
- After fix: Run `cargo xtask review` and `cargo test -p parchment-xtask` to verify

## Files Changed in This Session
1. `crates/parchment-coding/Cargo.toml` - new crate
2. `crates/parchment-coding/src/lib.rs` - domain models + CodingTaskCoordinator + TDD + VerificationEngine + RecoveryEngine
3. `crates/parchment-coding/src/patch.rs` - PatchStore/PatchReview/FileDiff
4. `crates/parchment-coding/src/edit.rs` - FileEditor with path guard
5. `crates/parchment-intel/Cargo.toml` + `src/lib.rs` - code intelligence module
6. `crates/parchment-storage/src/schema.rs` - SCHEMA_VERSION bumped to 2, new tables
7. `crates/parchment-storage/src/store/mod.rs` - coding task CRUD methods
8. `crates/parchment-core/src/lib.rs`, `main.rs`, `ota.rs`, `prose_view/blocks.rs`, `prose_view/mod.rs`, `strings.rs`, `theme.rs`, `ui_kit/mod.rs`, `worldbook_storage.rs` - rebrand strings
9. `crates/parchment-harness/src/lib.rs`, `mcp.rs`, `ssrf.rs` - rebrand strings
10. `crates/parchment-model/src/lib.rs`, `settings.rs` - rebrand strings
11. `crates/parchment-protocol/src/tokenizer.rs` - rebrand string
12. `crates/parchment-xtask/src/main.rs`, `src/ci.rs` - rebrand + fix JNI issue
13. `mobile/compose-app/` - multiple Kotlin files rebranded
14. `mobile/compose-app/src/androidMain/AndroidManifest.xml` - label changed
15. `mobile/android-app/build.gradle.kts` - (not changed - packageId preserved)
16. `installer/windows-installer.iss` - rebrand
17. `README.md`, `docs/*.md`, `TODO.md`, `AGENTS.md`, `CHANGELOG.md` - rebrand
18. `.github/workflows/build-installers.yml` - package IDs renamed
19. `.github/workflows/build-android.yml` - NEW Android-only CI workflow
20. `.github/workflows/build-installers.yml` - updated package names

## Remaining Work
1. **Fix CI**: `crates/parchment-xtask/src/ci.rs` lines 159 and 349 - `*p == *s` where `p: &String`, `s: &&str` fails. Fix: `p.as_str() == *s` (both `&str`) OR `p == s` (`&String == &str`).
2. Verify `cargo test -p parchment-xtask` passes
3. Verify `cargo clippy --workspace --exclude parchment-desktop --all-targets -- -D warnings` passes
4. Verify `cargo test --workspace --exclude parchment-desktop` passes
5. Then verify Android APK build and Kotlin tests
6. After CI green: PR ready for merge to main

## Key Files to Check Before PR
- `crates/parchment-coding/src/lib.rs` — core coding module
- `crates/parchment-coding/src/patch.rs` — diff engine  
- `crates/parchment-coding/src/edit.rs` - file editor
- `crates/parchment-intel/src/lib.rs` - code intel
- `crates/parchment-storage/src/schema.rs` - schema v2
- `crates/parchment-storage/src/store/mod.rs` - CRUD methods
- All user-visible strings renamed to YL Axiom

# YL Axiom — Session Handoff (compact)

## Branches
- `main` @ 051b771 (docs: Phase 7 verified green)
- `feat/axiom-coding-foundation` @ 28432ff (engine code, never merged to main)
- `feat/axiom-coding-ui` @ d113759 (UI wiring, never merged to main)

## What was accomplished

### Phase 1 — Rebrand (merged to main, 6ecab3c)
- User-visible strings renamed Parchment → YL Axiom (app name, window title, Android label, installer, README, docs, CI artifacts, OTA updater)
- Preserved: packageId io.parchment.ai, JNI class ParchmentNativeCore, crate names, storage IDs, migration keys, license, copyright, history

### Phase 2 — parchment-coding crate (on feature branch)
- `crates/parchment-coding/` with Task, TaskPlan, Subtask, AcceptanceCriterion, Checkpoint, Artifact, CodingHook domain models
- CodingTaskCoordinator: thin wrapper around AgentTurnRunner (owns task lifecycle, delegates model turns)
- SQLite schema v2: coding_tasks, coding_subtasks, coding_acceptance_criteria, coding_checkpoints, coding_artifacts, coding_hooks
- ParchmentStore CRUD: upsert_coding_task, load_coding_task_json, delete_coding_task, list_coding_task_ids

### Phase 4 — TDD + Verification + Recovery (on feature branch)
- SubtaskPhase: None/Red/Green/Refactor
- start_red_turn, start_green_turn, start_refactor_turn, complete_green_turn
- CodingHookResult + run_post_tool_use_hook, run_stop_hook
- VerificationEngine: run acceptance criteria, all_criteria_verified
- ErrorClass + classify_error, RecoveryStrategy + choose_recovery_strategy
- RecoveryEngine: attempt tracking, reset, bounded MAX_RECOVERY_ATTEMPTS=3
- 22 tests (engine core) + 9 tests (context) = 31 total

### Phase 5 — Patch/diff + FileEditor (on feature branch)
- patch.rs: PatchStore, PatchReview, FileDiff (uses parchment-prose diff engine)
- edit.rs: FileEditor with read_file, preview_edit, apply_patch, path confinement

### Phase 5b — parchment-intel (on feature branch)
- CodeIntelBackend trait, TextSymbolBackend (Rust/Kotlin), IntelRegistry
- Optional tree-sitter feature (not enabled)

### Phase 7 — Context engineering (on feature branch)
- context.rs: stable prefix, quantized compaction, tool-result clearing with evidence exclusion
- 9 unit tests

### Phase 9 — Axiom Coding UI (on feature branch)
- AxiomCodingScreen.kt: task list, empty state, task rows, new-task dialog
- AppMode (ASSISTANT/CHAT/CODING) + mode switch chips
- AxiomCodingStore.kt: thin Kotlin JSON mapping over JNI
- JNI bridge: nativeListCodingTaskIds, nativeLoadCodingTaskJson, nativeSaveCodingTaskJson, nativeDeleteCodingTask
- All using existing SepiaButton, SepiaSectionCard, KissVectorIcon, DesignTokens

## Current Blocker (CI)

**Rust Core clippy failure** in `crates/parchment-core/Cargo.toml`:
- `unused dependency jni` — jni is optional, only used behind `#[cfg(feature = "android-jni")]`
- `unused dependency parchment-coding` — same pattern

**Root cause**: The `unused_dependencies` workspace lint flags optional deps that are only used behind cfg gates in the default (network) build.

**Fix**: Make both deps non-optional:
```toml
jni = { version = "0.22" }
parchment-coding = { path = "../parchment-coding", default-features = false }
```
Then remove `dep:` prefixes from features:
```toml
android-jni = ["parchment-coding"]
```
And gate `jni_android` module on `#[cfg(feature = "android-jni")]` (already done).

Also need to gate `lock_store_for_jni` and `lock_store_for_jni_mut` on `#[cfg(feature = "android-jni")]` instead of `#[cfg(all(feature = "android-jni", feature = "network"))]`.

## Files Changed (feature branch only, not on main)
1. `crates/parchment-core/Cargo.toml` — added parchment-coding dep, jni optional
2. `crates/parchment-core/src/jni_android.rs` — 4 new JNI methods
3. `crates/parchment-core/src/lib.rs` — lock_store_for_jni helpers
4. `crates/parchment-storage/src/schema.rs` — schema v2 (coding tables)
5. `crates/parchment-storage/src/store/mod.rs` — coding CRUD
6. `crates/parchment-coding/` — entire new crate (lib.rs, patch.rs, edit.rs, context.rs)
7. `crates/parchment-intel/` — entire new crate
8. `mobile/compose-app/.../AxiomCodingScreen.kt` — real UI
9. `mobile/compose-app/.../AxiomCodingStore.kt` — thin Kotlin store
10. `mobile/compose-app/.../ParchmentNativeCore.kt` — JNI declarations
11. `mobile/compose-app/.../Strings.kt` — Axiom Coding strings
12. `mobile/compose-app/.../ParchmentApp.kt` — mode switch + wiring

## Remaining Work
1. Fix Cargo.toml (make deps non-optional, gate jni_android on android-jni only)
2. Merge feature branches to main
3. Full build verification (cargo check, cargo test, clippy, ktlint, APK)
4. Android runtime test on device
5. Windows exe build verification
6. Connect CodingTaskCoordinator to actual agent loop (currently no callers)
7. Phase 7 leftovers: disk spill, artifact store, subagent isolation

## Key Design Decisions
- Reuse existing infrastructure (AgentTurnRunner, ToolApprovalBroker, etc.) — no duplication
- Axiom Coding is additive — no existing functionality changed
- Package ID io.parchment.ai preserved (JNI symbols, storage, deep links)
- All UI from existing DesignTokens/ParchmentPalette/SepiaButton/SepiaSectionCard
- All text in Strings.kt (no inline text)
- ktlint dead-code gate: only add strings you use
- ktlint function-signature: body on signature line when it fits
