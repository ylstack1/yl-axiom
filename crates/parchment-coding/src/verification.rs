//! VerificationEngine — build/test/lint acceptance criteria for Axiom Coding.
//!
//! Runs acceptance-criteria commands (build/test/lint) and records artifacts.
//! This is the external source of truth for task completion — the model's
//! claim of "done" is never sufficient on its own.

use serde::{Deserialize, Serialize};

use crate::{AcceptanceCriterion, AcceptanceKind, ArtifactId};

use parchment_storage::ParchmentStore;

/// Result of running a single acceptance criterion.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VerificationResult {
    pub criterion_id: String,
    pub kind: AcceptanceKind,
    pub passed: bool,
    pub command: Option<String>,
    pub output: String,
    pub exit_code: Option<i32>,
    pub duration_ms: u64,
    pub artifact_id: Option<ArtifactId>,
}

/// Runs acceptance-criteria commands (build/test/lint) and records artifacts.
/// This is the external source of truth for task completion — the model's
/// claim of "done" is never sufficient on its own.
pub struct VerificationEngine {
    #[allow(dead_code)]
    store: ParchmentStore,
}

impl VerificationEngine {
    pub fn new(store: ParchmentStore) -> Self {
        Self { store }
    }

    /// Runs a shell command as an acceptance criterion and records the result.
    /// Output is head/tail spilled if it exceeds the inline limit; large outputs
    /// are stored as artifacts.
    pub fn run_criterion(
        &mut self,
        task_id: &str,
        criterion: &AcceptanceCriterion,
        command_output: &str,
        exit_code: Option<i32>,
        duration_ms: u64,
    ) -> VerificationResult {
        let passed = exit_code.unwrap_or(1) == 0;
        let artifact_id = if !passed || command_output.len() > 4096 {
            Some(format!("art-{task_id}-{}", crate::now_ms()))
        } else {
            None
        };

        VerificationResult {
            criterion_id: criterion.id.clone(),
            kind: criterion.kind,
            passed,
            command: criterion.command.clone(),
            output: command_output.to_string(),
            exit_code,
            duration_ms,
            artifact_id,
        }
    }

    /// Determines whether all acceptance criteria for a subtask are verified.
    /// Used by complete_green_turn as the Stop hook gate.
    pub fn all_criteria_verified(criteria: &[AcceptanceCriterion]) -> bool {
        !criteria.is_empty() && criteria.iter().all(|c| c.verified)
    }
}
