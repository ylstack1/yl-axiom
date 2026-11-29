Engine research (2026-11-27): Studied 8 open-source agent repos for turn-loop/approval/verification patterns. Best fits for YL Axiom (Rust shared-core + Android/desktop, no Termux/ProRoot):
- aacode-rs react_loop.rs: RunStatus/RunResult bounded ReAct loop, cancel via AtomicBool, prefix compaction
- yoagent ToolMiddleware: async approve/deny/modify per tool call -> maps to ToolApprovalBroker
- PhoneBuddySDK doom-loop detector: identical-tool-call stationarity break (8-turn nudge/16-turn hard break)
- musts validate/evidence: completion gate = verified results empty
- clawseed: static Rust core + pluggable permissioned extensions
Skip: rig (desktop/WASM only), clawseed (PRoot), closed-source OpenCode/Claude Code/PID (no source fetched).
Implementation order: A) wire CodingTaskCoordinator to AgentTurnRunner; B) VerificationEngine build/test/lint; C) ErrorClassifier+RecoveryEngine bounded retry; D) hook execution; E) TDD Red-Green-Refactor; F) git project discovery + per-session isolation; G) code-mode UI.
