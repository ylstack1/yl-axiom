# YL Axiom TODO

Updated 2026-11-20. AGENTS.md owns rules, rigor, and stable contracts. Finished tasks are removed; git history and CHANGELOG.md keep history.

## Current status

- Source: YL Axiom v3 toolchain, dependency, code idiom, and CI modernization (Rust 1.100.0 + Cargo lints/cooldown, base64 0.23.1, zip 9.8.1, Kotlin 2.4.21/Compose 1.12.2/AGP 9.3.3/Gradle 9.7.1, CycloneDX 3.6.1, Scorecard v2.6.0, GitHub Actions cache-mode + prebuilt xtask reuse + lead-overhead sharding).
- Last verified: 2026-12-02: cargo xtask fmt, affected, android-so, cargo build --release -p parchment-desktop, test UiGalleryTest, perf: PASS review, PASS rust (clippy -D warnings, Cargo unused-dep lints deny, 68 workspace + 2 slim android-jni tests), PASS android-so (1.93 MB, 4 PT_LOAD 16 KB aligned), ktlintCheck, debug APK built and installed via adb; commit f764c02 pushed to origin/feat/axiom-coding-engine. U-203 + sidebar enhancements complete: collapsible workspace groups, session list per workspace, plus button per workspace, side-by-side clone/new-workspace buttons, auto session title from first message, session rename/remove, project group display in chat list, session only created on first message, unified workspace/session tree (default Workspace folder + project folders, sessions nested by exact workspacePath match - sessions never appear in wrong workspace), project plus immediately creates new session, message persistence fixed.
- Next action: Coding UI - workspace picker sidebar, clone-from-git dialog, coding chat with agent tools (fs, shell, git, skills, instructions), per-workspace persistent chat. Then manual user checks (13.6, 17.1).

## Open tasks

For the user:
- [ ] 13.6 Screen readers & IME: verify Windows GPUI + Android with NVDA, TalkBack, and CJK IME composition (chat, composer, sidebar, settings, Ctrl+K palette) and report unlabeled or misordered controls.
- [ ] 17.1 Android phone check: install signed v3 APK, verify v2->SQLite WAL auto-migration, FTS5 search, edge-to-edge bars, Ctrl+G hardware keyboard, cold start (cargo xtask perf --android-install), swipe-kill checkpoint recovery, and Retry now after airplane mode.

Waiting on a measurement:
- [ ] 17.3 Android Composer TextFieldState: move Kotlin Android composer to TextFieldState leaf host if KeystrokeFrameProbeTest p95 nears 12 ms or phone typing lag appears.

## Coding Engine UI backlog (next)

- [x] U-201 Sidebar workspace picker - list workspaces grouped by project, active/archived states
- [x] U-202 Clone-from-git dialog - JGit embedded git with HTTPS credential support (username + PAT/password)
- [x] U-211 GitHub OAuth device flow - client ID/secret, device code + browser approval, scope recommendations (repo, workflow, read:user, user:email), PAT fallback
- [x] U-203 New workspace dialog - name, folder path, project group, skills toggle + sidebar enhancements (collapsible groups, session per workspace, rename/remove, side-by-side buttons)
- [ ] U-204 Coding chat screen - ManuscriptViewport with agent tools, per-workspace persistent context
- [ ] U-205 System skills library - markdown skills per workspace, load on demand
- [ ] U-206 Per-workspace instructions - AGENTS.md-style system prompt per workspace
- [ ] U-207 Diff-first file edits - preview, approve/deny, undo/rewind per change
- [ ] U-208 Build & Test dashboard - save commands, watch output, pass/fail per workspace
- [ ] U-209 Android shell access - Shizuku / Wireless ADB / root opt-in, app-uid fallback
- [ ] U-210 GitHub import - browse repos, clone into private workspace, commit & push

## Known gaps

No Android long-press menus (reserved for text selection). cargo xtask final disables config cache (signer validation). No CHARX archives; cards >512 KB drop raw copy. No persona profiles or full-duplex voice. Android MCP is HTTP-only. Shell is unsandboxed.

## External contract sources

- OpenAI: developers.openai.com/api/reference/resources/responses & chat/completions; guides/reasoning, prompt-caching, pricing, rate-limits, error-codes; codex/agent-approvals-security & sandboxing.
- Gemini: aistudio.google.com/api-reference/interactions-api, background-execution, thinking; ai.google.dev/gemini-api/docs/generate-content, thought-signatures, rate-limits (RetryInfo.retryDelay; PerDay QuotaFailure never retries).
- Anthropic: platform.claude.com/docs/en/api/messages, errors, rate-limits (retry-after; enforced_spend_limit_reached stops), streaming, prompt-caching, extended/adaptive thinking, effort, thinking-tool-workflows, pricing.
- DeepSeek & Rates: api-docs.deepseek.com/guides/thinking_mode; models.dev/api.json; openrouter.ai/api/v1/models; vercel.com/docs/ai-gateway; litellm model_prices_and_context_window.json.
- Platforms & Specs: Win32 SetThreadExecutionState/PowerSetRequest; Android FGS/Doze/16 KB ELF (-Wl,-z,max-page-size=16384); MCP 2025-11-25 & 2026-07-28 (404 session renew once); Character Card Spec V3; OWASP SSRF; GitHub release asset sha256: digest.
