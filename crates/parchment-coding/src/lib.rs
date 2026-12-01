//! Axiom Coding — autonomous software-engineering module for YL Axiom.
//!
//! This crate extends the existing Parchment agent harness with a coding task
//! lifecycle: planning, dependency-aware subtasks, acceptance criteria, TDD
//! execution (Red → Green → Refactor), checkpoints, verification, and recovery.
//!
//! It is a thin coordinator around `AgentTurnRunner`; it does not replace the
//! working agent loop. Completion is based on verified results (tests pass),
//! not model claims.
//!
//! Cargo feature `network` enables the shared `parchment-core` network runtime
//! (ProtocolClient, RegistryCatalogClient, O200kTokenizer) for model calls.
//! Without it, the crate compiles to pure domain models + coordinator logic,
//! suitable for the slim Android JNI build.

use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub mod context;
pub mod coordinator;
pub mod edit;
pub mod patch;
pub mod recovery;
pub mod verification;
pub mod workspace;

pub use context::{
    CodingContext, ContextSection, SectionKind, ToolResultContext, assemble, compact_history,
    is_compaction_boundary, is_evidence_tool, should_clear_result,
};
pub use coordinator::CodingTaskCoordinator;
pub use edit::FileEditor;
pub use patch::{PatchError, PatchReview, PatchStatus, PatchStore};
pub use recovery::{RecoveryEngine, choose_recovery_strategy, classify_error};
pub use verification::VerificationEngine;
pub use workspace::{
    ProjectGroup, ProjectGroupId, Workspace, WorkspaceError, WorkspaceId, WorkspaceManager,
    WorkspaceState,
};

/// Opaque task handle — a UUID-style string that never exposes internal state.
pub type TaskId = String;
/// Opaque subtask handle.
pub type SubtaskId = String;
/// Opaque checkpoint handle.
pub type CheckpointId = String;
/// Opaque artifact handle.
pub type ArtifactId = String;

/// Current time in milliseconds since the Unix epoch.
fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

/// Top-level persistent unit of autonomous coding work.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Task {
    pub id: TaskId,
    pub title: String,
    pub description: String,
    pub state: TaskState,
    pub workspace_path: String,
    pub repo_url: Option<String>,
    pub created_at_ms: i64,
    pub updated_at_ms: i64,
    pub completed_at_ms: Option<i64>,
    pub acceptance_criteria: Vec<AcceptanceCriterion>,
    pub plan: Option<TaskPlan>,
    pub checkpoints: Vec<Checkpoint>,
    pub artifacts: Vec<Artifact>,
    pub subtasks: Vec<Subtask>,
    pub current_subtask_index: usize,
    pub owner_session_id: String,
    pub owner_run_id: Option<String>,
}

impl Task {
    pub fn new(
        id: TaskId,
        title: String,
        description: String,
        workspace_path: String,
        owner_session_id: String,
    ) -> Self {
        let now = now_ms();
        Self {
            id,
            title,
            description,
            state: TaskState::Pending,
            workspace_path,
            repo_url: None,
            created_at_ms: now,
            updated_at_ms: now,
            completed_at_ms: None,
            acceptance_criteria: Vec::new(),
            plan: None,
            checkpoints: Vec::new(),
            artifacts: Vec::new(),
            subtasks: Vec::new(),
            current_subtask_index: 0,
            owner_session_id,
            owner_run_id: None,
        }
    }

    pub fn updated_at(&mut self) {
        self.updated_at_ms = now_ms();
    }
}

/// Task lifecycle states.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TaskState {
    #[default]
    Pending,
    Planning,
    Executing,
    Reviewing,
    Verified,
    Completed,
    Failed,
    Blocked,
    Paused,
}

impl TaskState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "PENDING",
            Self::Planning => "PLANNING",
            Self::Executing => "EXECUTING",
            Self::Reviewing => "REVIEWING",
            Self::Verified => "VERIFIED",
            Self::Completed => "COMPLETED",
            Self::Failed => "FAILED",
            Self::Blocked => "BLOCKED",
            Self::Paused => "PAUSED",
        }
    }
}

/// Dependency-aware plan: subtasks ordered by `depends_on`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskPlan {
    pub goal: String,
    pub subtasks: Vec<Subtask>,
    pub estimated_steps: u32,
}

/// A single unit of work within a task.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Subtask {
    pub id: SubtaskId,
    pub title: String,
    pub description: String,
    pub kind: SubtaskKind,
    pub state: SubtaskState,
    pub depends_on: Vec<SubtaskId>,
    pub acceptance_criteria: Vec<AcceptanceCriterion>,
    pub completed_at_ms: Option<i64>,
}

impl Subtask {
    pub fn new(
        id: SubtaskId,
        title: String,
        description: String,
        kind: SubtaskKind,
        depends_on: Vec<SubtaskId>,
    ) -> Self {
        Self {
            id,
            title,
            description,
            kind,
            state: SubtaskState::Pending,
            depends_on,
            acceptance_criteria: Vec::new(),
            completed_at_ms: None,
        }
    }
}

/// What kind of work a subtask performs — drives the TDD loop.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SubtaskKind {
    #[default]
    Explore,
    WriteTests,
    Implement,
    Refactor,
    Verify,
}

impl SubtaskKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Explore => "EXPLORE",
            Self::WriteTests => "WRITE_TESTS",
            Self::Implement => "IMPLEMENT",
            Self::Refactor => "REFACTOR",
            Self::Verify => "VERIFY",
        }
    }
}

/// Subtask execution states.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SubtaskState {
    #[default]
    Pending,
    InProgress,
    Verified,
    Blocked,
    Skipped,
    Failed,
}

impl SubtaskState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "PENDING",
            Self::InProgress => "IN_PROGRESS",
            Self::Verified => "VERIFIED",
            Self::Blocked => "BLOCKED",
            Self::Skipped => "SKIPPED",
            Self::Failed => "FAILED",
        }
    }
}

/// A measurable acceptance criterion for a task or subtask.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AcceptanceCriterion {
    pub id: String,
    pub description: String,
    pub kind: AcceptanceKind,
    pub command: Option<String>,
    pub expected: Option<String>,
    pub verified: bool,
    pub verified_at_ms: Option<i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AcceptanceKind {
    Build,
    Test,
    Lint,
    Review,
    FileExists,
    Custom,
}

impl AcceptanceKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Build => "BUILD",
            Self::Test => "TEST",
            Self::Lint => "LINT",
            Self::Review => "REVIEW",
            Self::FileExists => "FILE_EXISTS",
            Self::Custom => "CUSTOM",
        }
    }
}

/// A point-in-time recovery snapshot reference.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Checkpoint {
    pub id: CheckpointId,
    pub task_id: TaskId,
    pub subtask_id: Option<SubtaskId>,
    pub created_at_ms: i64,
    pub description: String,
    pub snapshot_ref: String,
    pub resumable: bool,
}

/// A durable output artifact (patch, diff, build log, test result, review report).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Artifact {
    pub id: ArtifactId,
    pub task_id: TaskId,
    pub kind: ArtifactKind,
    pub path: Option<String>,
    pub content_hash: Option<String>,
    pub bytes: u64,
    pub created_at_ms: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ArtifactKind {
    Patch,
    Diff,
    BuildLog,
    TestResult,
    ReviewReport,
    ErrorReport,
}

impl ArtifactKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Patch => "PATCH",
            Self::Diff => "DIFF",
            Self::BuildLog => "BUILD_LOG",
            Self::TestResult => "TEST_RESULT",
            Self::ReviewReport => "REVIEW_REPORT",
            Self::ErrorReport => "ERROR_REPORT",
        }
    }
}

/// Deterministic verification gate: runs after file-mutating tool calls.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CodingHook {
    pub id: String,
    pub event: HookEvent,
    pub matcher: String,
    pub command: String,
    pub timeout_ms: u64,
    pub blocking: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum HookEvent {
    PostToolUse,
    Stop,
}

impl HookEvent {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::PostToolUse => "POST_TOOL_USE",
            Self::Stop => "STOP",
        }
    }
}

/// TDD phase for a subtask.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SubtaskPhase {
    /// No TDD phase active (Explore/Verify subtasks).
    None,
    /// Red: write failing tests, implementation forbidden this turn.
    Red,
    /// Green: implement minimum to pass, test files read-only.
    Green,
    /// Refactor: clean up, suite must stay green.
    Refactor,
}

/// Result of running a coding hook gate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodingHookResult {
    pub hook_id: String,
    pub event: HookEvent,
    pub passed: bool,
    pub output: String,
    pub exit_code: Option<i32>,
}

/// Result of one autonomous coding turn: model generation + tool execution loop.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TurnResult {
    pub task_id: TaskId,
    pub subtask_id: Option<SubtaskId>,
    pub phase: SubtaskPhase,
    pub content: String,
    pub tool_calls_executed: usize,
    pub verification_passed: bool,
    pub recovery_used: usize,
    pub turn_complete: bool,
}

/// Errors from the coding coordinator.
#[derive(Debug, Error)]
pub enum CodingError {
    #[error("task not found: {0}")]
    TaskNotFound(TaskId),
    #[error("subtask not found: {0}")]
    SubtaskNotFound(SubtaskId),
    #[error("invalid state transition: {0}")]
    InvalidTransition(String),
    #[error("workspace not found: {0}")]
    WorkspaceNotFound(WorkspaceId),
    #[error("workspace already exists: {0}")]
    WorkspaceAlreadyExists(WorkspaceId),
    #[error("invalid root path: {0}")]
    InvalidRootPath(String),
    #[error("storage: {0}")]
    Storage(String),
    #[error("verification failed: {0}")]
    VerificationFailed(String),
    #[error("recovery exhausted: {0}")]
    RecoveryExhausted(String),
}

impl From<parchment_storage::StorageError> for CodingError {
    fn from(err: parchment_storage::StorageError) -> Self {
        Self::Storage(err.to_string())
    }
}
