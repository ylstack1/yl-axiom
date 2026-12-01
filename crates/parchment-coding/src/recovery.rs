//! Error recovery (bounded) for Axiom Coding.
//!
//! Classifies coding task errors into recovery categories and applies bounded
//! recovery strategies. Never retries beyond MAX_RECOVERY_ATTEMPTS — escalates
//! to the user when recovery is exhausted.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::SubtaskId;

/// Classification of a coding task error for bounded recovery.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ErrorClass {
    CompileError,
    TestFailure,
    LintFailure,
    PermissionDenied,
    NetworkError,
    ToolError,
    Unknown,
}

/// Result of a bounded recovery attempt.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecoveryAttempt {
    pub attempt: u32,
    pub error_class: ErrorClass,
    pub strategy: RecoveryStrategy,
    pub succeeded: bool,
    pub output: String,
}

/// Recovery strategy applied after a classified error.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RecoveryStrategy {
    RetryWithFix,
    RollbackToCheckpoint,
    EscalateToUser,
    SkipSubtask,
}

/// Classifies an error from tool output/exit code into a recovery category.
pub fn classify_error(exit_code: Option<i32>, output: &str) -> ErrorClass {
    let out = output.to_ascii_lowercase();
    if exit_code == Some(126) || exit_code == Some(127) {
        return ErrorClass::PermissionDenied;
    }
    if out.contains("permission denied") || out.contains("access denied") {
        return ErrorClass::PermissionDenied;
    }
    if out.contains("compile error") || out.contains("error[") || out.contains("cannot find") {
        return ErrorClass::CompileError;
    }
    if out.contains("test failed") || out.contains("assertion failed") || out.contains("panicked") {
        return ErrorClass::TestFailure;
    }
    if out.contains("warning") && out.contains("lint") {
        return ErrorClass::LintFailure;
    }
    if out.contains("network") || out.contains("timeout") || out.contains("connection") {
        return ErrorClass::NetworkError;
    }
    if out.contains("tool error") || out.contains("tool failed") {
        return ErrorClass::ToolError;
    }
    ErrorClass::Unknown
}

/// Maximum recovery attempts per subtask before escalating.
pub const MAX_RECOVERY_ATTEMPTS: u32 = 3;

/// Chooses a recovery strategy based on error class and attempt count.
pub fn choose_recovery_strategy(error_class: ErrorClass, attempt: u32) -> RecoveryStrategy {
    match error_class {
        ErrorClass::PermissionDenied => RecoveryStrategy::EscalateToUser,
        ErrorClass::NetworkError if attempt < MAX_RECOVERY_ATTEMPTS => {
            RecoveryStrategy::RetryWithFix
        }
        ErrorClass::CompileError if attempt < MAX_RECOVERY_ATTEMPTS => {
            RecoveryStrategy::RetryWithFix
        }
        ErrorClass::TestFailure if attempt < MAX_RECOVERY_ATTEMPTS => {
            RecoveryStrategy::RetryWithFix
        }
        ErrorClass::LintFailure if attempt < MAX_RECOVERY_ATTEMPTS => {
            RecoveryStrategy::RetryWithFix
        }
        _ if attempt >= MAX_RECOVERY_ATTEMPTS => RecoveryStrategy::RollbackToCheckpoint,
        _ => RecoveryStrategy::EscalateToUser,
    }
}

/// Bounded recovery engine for coding task errors.
///
/// Tracks attempt counts per subtask and classifies errors to determine
/// recovery strategy. Never retries beyond MAX_RECOVERY_ATTEMPTS — escalates
/// to the user when recovery is exhausted.
#[derive(Default)]
pub struct RecoveryEngine {
    attempt_counts: BTreeMap<SubtaskId, u32>,
}

impl RecoveryEngine {
    pub fn new() -> Self {
        Self::default()
    }

    /// Record a failed verification and determine recovery strategy.
    /// Returns the strategy to apply and whether recovery is exhausted.
    pub fn attempt_recovery(
        &mut self,
        subtask_id: &str,
        exit_code: Option<i32>,
        output: &str,
    ) -> (RecoveryStrategy, bool) {
        let count = self
            .attempt_counts
            .entry(subtask_id.to_string())
            .or_insert(0);
        *count += 1;
        let attempt = *count;

        let error_class = classify_error(exit_code, output);
        let strategy = choose_recovery_strategy(error_class, attempt);

        let exhausted =
            attempt >= MAX_RECOVERY_ATTEMPTS || strategy == RecoveryStrategy::EscalateToUser;

        (strategy, exhausted)
    }

    /// Reset attempt count for a subtask (called on successful verification).
    pub fn reset(&mut self, subtask_id: &str) {
        self.attempt_counts.remove(subtask_id);
    }

    /// Get current attempt count for a subtask.
    pub fn attempt_count(&self, subtask_id: &str) -> u32 {
        self.attempt_counts.get(subtask_id).copied().unwrap_or(0)
    }
}
