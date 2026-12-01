//! CodingTaskCoordinator — autonomous coding task lifecycle coordinator.
//!
//! Thin coordinator around `AgentTurnRunner`. Owns task lifecycle (plan →
//! execute → verify → complete) and delegates per-turn model interaction to
//! the existing agent loop. Does not duplicate tool dispatch or permission
//! authority.

use std::collections::BTreeMap;
use std::path::Path;

use parchment_storage::ParchmentStore;
use serde_json;

use crate::{
    Artifact, Checkpoint, CheckpointId, CodingError, CodingHook, CodingHookResult, HookEvent,
    ProjectGroup, ProjectGroupId, RecoveryEngine, Subtask, SubtaskId, SubtaskPhase, SubtaskState,
    Task, TaskId, TaskState, TurnResult, Workspace, WorkspaceId, WorkspaceState,
};

/// Thin coordinator around `AgentTurnRunner`. Owns task lifecycle (plan →
/// execute → verify → complete) and delegates per-turn model interaction to
/// the existing agent loop. Does not duplicate tool dispatch or permission
/// authority.
pub struct CodingTaskCoordinator<'a> {
    store: &'a mut ParchmentStore,
    tasks: BTreeMap<TaskId, Task>,
    workspaces: BTreeMap<WorkspaceId, Workspace>,
    recovery_engine: RecoveryEngine,
}

impl<'a> CodingTaskCoordinator<'a> {
    /// Opens or creates a coding task store and loads all existing tasks and workspaces.
    pub fn new(store: &'a mut ParchmentStore) -> Result<Self, CodingError> {
        let mut tasks = BTreeMap::new();
        let ids = store.list_coding_task_ids(None)?;
        for id in ids {
            if let Some(json) = store.load_coding_task_json(&id)?
                && let Ok(task) = serde_json::from_str::<Task>(&json)
            {
                tasks.insert(id, task);
            }
        }
        let mut workspaces = BTreeMap::new();
        let ws_ids = store.list_workspace_ids(None)?;
        for id in ws_ids {
            if let Some(json) = store.load_workspace_json(&id)?
                && let Ok(workspace) = serde_json::from_str::<Workspace>(&json)
            {
                workspaces.insert(id, workspace);
            }
        }
        Ok(Self {
            store,
            tasks,
            workspaces,
            recovery_engine: RecoveryEngine::new(),
        })
    }

    /// Create a new coding task in the Pending state and persist it.
    pub fn create_task(
        &mut self,
        id: TaskId,
        title: String,
        description: String,
        workspace_path: String,
        owner_session_id: String,
    ) -> Result<Task, CodingError> {
        let task = Task::new(
            id.clone(),
            title,
            description,
            workspace_path,
            owner_session_id,
        );
        Self::persist_to_store(self.store, &task)?;
        self.tasks.insert(id, task.clone());
        Ok(task)
    }

    /// Load an existing task by ID from the in-memory cache.
    pub fn get_task(&self, id: &str) -> Option<&Task> {
        self.tasks.get(id)
    }

    /// Load a task from storage into the cache.
    pub fn load_task(&mut self, id: &str) -> Result<Option<Task>, CodingError> {
        if let Some(task) = self.tasks.get(id) {
            return Ok(Some(task.clone()));
        }
        if let Some(json) = self.store.load_coding_task_json(id)? {
            let task: Task =
                serde_json::from_str(&json).map_err(|e| CodingError::Storage(e.to_string()))?;
            self.tasks.insert(id.to_string(), task.clone());
            return Ok(Some(task));
        }
        Ok(None)
    }

    /// Transition a task to a new state and persist.
    pub fn set_task_state(&mut self, id: &str, state: TaskState) -> Result<(), CodingError> {
        let task = self
            .tasks
            .get_mut(id)
            .ok_or_else(|| CodingError::TaskNotFound(id.to_string()))?;
        task.state = state;
        task.updated_at();
        let task_clone = task.clone();
        Self::persist_to_store(self.store, &task_clone)?;
        Ok(())
    }

    /// Add a subtask to a task and persist.
    pub fn add_subtask(
        &mut self,
        task_id: &str,
        subtask: Subtask,
    ) -> Result<SubtaskId, CodingError> {
        let subtask_id = subtask.id.clone();
        let task = self
            .tasks
            .get_mut(task_id)
            .ok_or_else(|| CodingError::TaskNotFound(task_id.to_string()))?;
        task.subtasks.push(subtask);
        task.updated_at();
        let task_clone = task.clone();
        Self::persist_to_store(self.store, &task_clone)?;
        Ok(subtask_id)
    }

    /// Create a checkpoint for resumption and persist.
    pub fn create_checkpoint(
        &mut self,
        task_id: &str,
        subtask_id: Option<SubtaskId>,
        description: String,
        snapshot_ref: String,
    ) -> Result<CheckpointId, CodingError> {
        let checkpoint_id = format!("cp-{task_id}-{}", crate::now_ms());
        let checkpoint = Checkpoint {
            id: checkpoint_id.clone(),
            task_id: task_id.to_string(),
            subtask_id,
            created_at_ms: crate::now_ms(),
            description,
            snapshot_ref,
            resumable: true,
        };
        let task = self
            .tasks
            .get_mut(task_id)
            .ok_or_else(|| CodingError::TaskNotFound(task_id.to_string()))?;
        task.checkpoints.push(checkpoint);
        task.updated_at();
        let task_clone = task.clone();
        Self::persist_to_store(self.store, &task_clone)?;
        Ok(checkpoint_id)
    }

    /// Serializes and persists a task to storage.
    fn persist_to_store(store: &mut ParchmentStore, task: &Task) -> Result<(), CodingError> {
        let task_json =
            serde_json::to_string(task).map_err(|e| CodingError::Storage(e.to_string()))?;
        store.upsert_coding_task(
            &task.id,
            &task.title,
            &task.description,
            task.state.as_str(),
            &task.workspace_path,
            task.repo_url.as_deref().unwrap_or(""),
            task.created_at_ms,
            task.updated_at_ms,
            task.completed_at_ms,
            &task_json,
            &task.owner_session_id,
            task.owner_run_id.as_deref(),
        )?;
        Ok(())
    }

    /// Record an artifact produced during a task and persist.
    pub fn add_artifact(&mut self, task_id: &str, artifact: Artifact) -> Result<(), CodingError> {
        let task = self
            .tasks
            .get_mut(task_id)
            .ok_or_else(|| CodingError::TaskNotFound(task_id.to_string()))?;
        task.artifacts.push(artifact);
        task.updated_at();
        let task_clone = task.clone();
        Self::persist_to_store(self.store, &task_clone)?;
        Ok(())
    }

    /// Mark an acceptance criterion as verified and persist.
    pub fn verify_criterion(
        &mut self,
        task_id: &str,
        criterion_id: &str,
    ) -> Result<(), CodingError> {
        let task = self
            .tasks
            .get_mut(task_id)
            .ok_or_else(|| CodingError::TaskNotFound(task_id.to_string()))?;
        let mut found = false;
        for criterion in &mut task.acceptance_criteria {
            if criterion.id == criterion_id {
                criterion.verified = true;
                criterion.verified_at_ms = Some(crate::now_ms());
                found = true;
                break;
            }
        }
        if !found {
            for subtask in &mut task.subtasks {
                for criterion in &mut subtask.acceptance_criteria {
                    if criterion.id == criterion_id {
                        criterion.verified = true;
                        criterion.verified_at_ms = Some(crate::now_ms());
                        found = true;
                        break;
                    }
                }
                if found {
                    break;
                }
            }
        }
        if found {
            task.updated_at();
            let task_clone = task.clone();
            Self::persist_to_store(self.store, &task_clone)?;
            Ok(())
        } else {
            Err(CodingError::VerificationFailed(format!(
                "criterion {criterion_id} not found in task {task_id}"
            )))
        }
    }

    // ── TDD phase management (Red → Green → Refactor) ──────────────────────

    /// Start the Red turn: write failing tests. Implementation edits are
    /// forbidden this turn. Returns the subtask's new phase.
    pub fn start_red_turn(
        &mut self,
        task_id: &str,
        subtask_id: &str,
    ) -> Result<SubtaskPhase, CodingError> {
        let task = self
            .tasks
            .get_mut(task_id)
            .ok_or_else(|| CodingError::TaskNotFound(task_id.to_string()))?;
        let subtask = task
            .subtasks
            .iter_mut()
            .find(|s| s.id == subtask_id)
            .ok_or_else(|| CodingError::SubtaskNotFound(subtask_id.to_string()))?;
        subtask.kind = crate::SubtaskKind::WriteTests;
        subtask.state = SubtaskState::InProgress;
        task.updated_at();
        let task_clone = task.clone();
        Self::persist_to_store(self.store, &task_clone)?;
        Ok(SubtaskPhase::Red)
    }

    /// Start the Green turn: implement minimum to pass. Test files are
    /// read-only this turn (enforced by the hook layer, not by prompt).
    pub fn start_green_turn(
        &mut self,
        task_id: &str,
        subtask_id: &str,
    ) -> Result<SubtaskPhase, CodingError> {
        let task = self
            .tasks
            .get_mut(task_id)
            .ok_or_else(|| CodingError::TaskNotFound(task_id.to_string()))?;
        let subtask = task
            .subtasks
            .iter_mut()
            .find(|s| s.id == subtask_id)
            .ok_or_else(|| CodingError::SubtaskNotFound(subtask_id.to_string()))?;
        subtask.kind = crate::SubtaskKind::Implement;
        subtask.state = SubtaskState::InProgress;
        task.updated_at();
        let task_clone = task.clone();
        Self::persist_to_store(self.store, &task_clone)?;
        Ok(SubtaskPhase::Green)
    }

    /// Start the Refactor turn: clean up while the suite stays green.
    pub fn start_refactor_turn(
        &mut self,
        task_id: &str,
        subtask_id: &str,
    ) -> Result<SubtaskPhase, CodingError> {
        let task = self
            .tasks
            .get_mut(task_id)
            .ok_or_else(|| CodingError::TaskNotFound(task_id.to_string()))?;
        let subtask = task
            .subtasks
            .iter_mut()
            .find(|s| s.id == subtask_id)
            .ok_or_else(|| CodingError::SubtaskNotFound(subtask_id.to_string()))?;
        subtask.kind = crate::SubtaskKind::Refactor;
        subtask.state = SubtaskState::InProgress;
        task.updated_at();
        let task_clone = task.clone();
        Self::persist_to_store(self.store, &task_clone)?;
        Ok(SubtaskPhase::Refactor)
    }

    /// Complete the Green turn: mark subtask Verified only if all its
    /// acceptance criteria are verified. A turn may not end while acceptance
    /// tests fail (Stop hook).
    pub fn complete_green_turn(
        &mut self,
        task_id: &str,
        subtask_id: &str,
    ) -> Result<SubtaskPhase, CodingError> {
        let task = self
            .tasks
            .get_mut(task_id)
            .ok_or_else(|| CodingError::TaskNotFound(task_id.to_string()))?;
        let subtask = task
            .subtasks
            .iter_mut()
            .find(|s| s.id == subtask_id)
            .ok_or_else(|| CodingError::SubtaskNotFound(subtask_id.to_string()))?;

        // All acceptance criteria must be verified before Green completes.
        let all_verified = subtask.acceptance_criteria.iter().all(|c| c.verified);
        if !all_verified {
            return Err(CodingError::VerificationFailed(format!(
                "subtask {subtask_id} has unverified acceptance criteria; Stop hook blocks turn end"
            )));
        }

        subtask.state = SubtaskState::Verified;
        subtask.completed_at_ms = Some(crate::now_ms());
        task.updated_at();
        let task_clone = task.clone();
        Self::persist_to_store(self.store, &task_clone)?;
        Ok(SubtaskPhase::Refactor)
    }

    /// Run one autonomous coding turn for a subtask.
    ///
    /// The Kotlin host drives the model + tool loop (via JNI) and passes the
    /// resulting content and tool-call count here. This method marks the
    /// subtask in progress, runs verification against acceptance criteria,
    /// performs bounded recovery on failure, and persists the final state.
    /// Returns a [TurnResult] summarizing what happened.
    pub fn run_turn(
        &mut self,
        task_id: &str,
        subtask_id: &str,
        model_content: &str,
        tool_calls_executed: usize,
    ) -> Result<TurnResult, CodingError> {
        let task = self
            .tasks
            .get(task_id)
            .ok_or_else(|| CodingError::TaskNotFound(task_id.to_string()))?;
        let all_verified = task
            .subtasks
            .iter()
            .find(|s| s.id == subtask_id)
            .ok_or_else(|| CodingError::SubtaskNotFound(subtask_id.to_string()))?
            .acceptance_criteria
            .iter()
            .all(|c| c.verified);

        // When no explicit acceptance criteria are set, the model running tools
        // (build/test/lint via the agent loop) is the verification signal.
        let has_criteria = self
            .tasks
            .get(task_id)
            .and_then(|t| t.subtasks.iter().find(|s| s.id == subtask_id))
            .map(|s| !s.acceptance_criteria.is_empty())
            .unwrap_or(false);
        let verification_passed = if all_verified {
            true
        } else {
            !has_criteria && tool_calls_executed > 0
        };

        // Mark subtask in progress.
        let task_clone;
        {
            let task = self
                .tasks
                .get_mut(task_id)
                .ok_or_else(|| CodingError::TaskNotFound(task_id.to_string()))?;
            let subtask = task
                .subtasks
                .iter_mut()
                .find(|s| s.id == subtask_id)
                .ok_or_else(|| CodingError::SubtaskNotFound(subtask_id.to_string()))?;
            subtask.state = SubtaskState::InProgress;
            task.updated_at();
            task_clone = task.clone();
        }
        Self::persist_to_store(self.store, &task_clone)?;

        // Run the model + tool loop (driven by the Kotlin host via JNI).
        let content = model_content.to_string();

        // PostToolUse hook wiring is Phase D.
        let mut recovery_used = 0;

        // Bounded recovery: if verification failed, attempt recovery up to MAX.
        if !verification_passed {
            let (_strategy, exhausted) = self
                .recovery_engine
                .attempt_recovery(subtask_id, None, &content);
            recovery_used += 1;
            if exhausted {
                let task = self
                    .tasks
                    .get_mut(task_id)
                    .ok_or_else(|| CodingError::TaskNotFound(task_id.to_string()))?;
                let subtask = task
                    .subtasks
                    .iter_mut()
                    .find(|s| s.id == subtask_id)
                    .ok_or_else(|| CodingError::SubtaskNotFound(subtask_id.to_string()))?;
                subtask.state = SubtaskState::Blocked;
                task.updated_at();
                let task_clone = task.clone();
                Self::persist_to_store(self.store, &task_clone)?;
                return Ok(TurnResult {
                    task_id: task_id.to_string(),
                    subtask_id: Some(subtask_id.to_string()),
                    phase: SubtaskPhase::None,
                    content,
                    tool_calls_executed,
                    verification_passed: false,
                    recovery_used,
                    turn_complete: false,
                });
            }
        }

        // Persist final state.
        let phase = if verification_passed {
            SubtaskPhase::Refactor
        } else {
            SubtaskPhase::None
        };
        let task_clone;
        {
            let task = self
                .tasks
                .get_mut(task_id)
                .ok_or_else(|| CodingError::TaskNotFound(task_id.to_string()))?;
            let subtask = task
                .subtasks
                .iter_mut()
                .find(|s| s.id == subtask_id)
                .ok_or_else(|| CodingError::SubtaskNotFound(subtask_id.to_string()))?;
            subtask.state = if verification_passed {
                SubtaskState::Verified
            } else {
                SubtaskState::InProgress
            };
            task.updated_at();
            task_clone = task.clone();
        }
        Self::persist_to_store(self.store, &task_clone)?;

        Ok(TurnResult {
            task_id: task_id.to_string(),
            subtask_id: Some(subtask_id.to_string()),
            phase,
            content,
            tool_calls_executed,
            verification_passed,
            recovery_used,
            turn_complete: verification_passed,
        })
    }

    // ── Hook execution gates ───────────────────────────────────────────────

    /// Run a PostToolUse hook after a file-mutating tool call.
    /// Returns whether the hook passed (lint/format clean).
    pub fn run_post_tool_use_hook(
        &self,
        _task_id: &str,
        hook: &CodingHook,
        command_output: &str,
        exit_code: Option<i32>,
    ) -> CodingHookResult {
        let passed = exit_code.unwrap_or(1) == 0;
        CodingHookResult {
            hook_id: hook.id.clone(),
            event: HookEvent::PostToolUse,
            passed,
            output: command_output.to_string(),
            exit_code,
        }
    }

    /// Run a Stop hook: blocks turn end if acceptance tests fail.
    /// Returns whether the turn may proceed (tests passing).
    pub fn run_stop_hook(
        &self,
        _task_id: &str,
        hook: &CodingHook,
        acceptance_passing: bool,
    ) -> CodingHookResult {
        let passed = acceptance_passing;
        CodingHookResult {
            hook_id: hook.id.clone(),
            event: HookEvent::Stop,
            passed,
            output: if passed {
                "Acceptance tests passing; turn may end.".to_string()
            } else {
                "Acceptance tests failing; Stop hook blocks turn end.".to_string()
            },
            exit_code: if passed { Some(0) } else { Some(1) },
        }
    }

    // ── Workspace management ─────────────────────────────────────────────

    /// Returns all workspaces, newest first.
    pub fn workspaces(&self) -> impl Iterator<Item = &Workspace> {
        let mut list: Vec<&Workspace> = self.workspaces.values().collect();
        list.sort_by_key(|w| std::cmp::Reverse(w.updated_at_ms));
        list.into_iter()
    }

    /// Get a workspace by id.
    pub fn get_workspace(&self, id: &str) -> Option<&Workspace> {
        self.workspaces.get(id)
    }

    /// Create a new workspace and persist it.
    pub fn create_workspace(
        &mut self,
        id: WorkspaceId,
        name: String,
        root_path: String,
        project_group_id: Option<ProjectGroupId>,
    ) -> Result<Workspace, CodingError> {
        if self.workspaces.contains_key(&id) {
            return Err(CodingError::WorkspaceAlreadyExists(id));
        }
        if !Path::new(&root_path).exists() {
            return Err(CodingError::InvalidRootPath(root_path));
        }
        let mut workspace = Workspace::new(
            id.clone(),
            name,
            root_path.clone(),
            project_group_id.clone(),
        );
        workspace.updated_at();
        Self::persist_workspace_to_store(self.store, &workspace)?;
        self.workspaces.insert(id.clone(), workspace.clone());
        Ok(workspace)
    }

    /// Update a workspace's fields and persist.
    #[allow(clippy::too_many_arguments)]
    pub fn update_workspace(
        &mut self,
        id: &str,
        name: Option<String>,
        repo_url: Option<Option<String>>,
        branch: Option<Option<String>>,
        instructions_path: Option<Option<String>>,
        skills_enabled: Option<bool>,
        state: Option<WorkspaceState>,
    ) -> Result<Workspace, CodingError> {
        let workspace = self
            .workspaces
            .get_mut(id)
            .ok_or_else(|| CodingError::WorkspaceNotFound(id.to_string()))?;
        if let Some(n) = name {
            workspace.name = n;
        }
        if let Some(url) = repo_url {
            workspace.repo_url = url;
        }
        if let Some(b) = branch {
            workspace.branch = b;
        }
        if let Some(p) = instructions_path {
            workspace.instructions_path = p;
        }
        if let Some(s) = skills_enabled {
            workspace.skills_enabled = s;
        }
        if let Some(s) = state {
            workspace.state = s;
        }
        workspace.updated_at();
        let clone = workspace.clone();
        Self::persist_workspace_to_store(self.store, &clone)?;
        Ok(clone)
    }

    /// Set a workspace's git remote and branch.
    pub fn set_git_remote(
        &mut self,
        id: &str,
        repo_url: String,
        branch: Option<String>,
    ) -> Result<(), CodingError> {
        let workspace = self
            .workspaces
            .get_mut(id)
            .ok_or_else(|| CodingError::WorkspaceNotFound(id.to_string()))?;
        workspace.repo_url = Some(repo_url);
        workspace.branch = branch;
        workspace.updated_at();
        let clone = workspace.clone();
        Self::persist_workspace_to_store(self.store, &clone)?;
        Ok(())
    }

    /// Set per-workspace instructions path (AGENTS.md style).
    pub fn set_instructions_path(
        &mut self,
        id: &str,
        path: Option<String>,
    ) -> Result<(), CodingError> {
        let workspace = self
            .workspaces
            .get_mut(id)
            .ok_or_else(|| CodingError::WorkspaceNotFound(id.to_string()))?;
        workspace.instructions_path = path;
        workspace.updated_at();
        let clone = workspace.clone();
        Self::persist_workspace_to_store(self.store, &clone)?;
        Ok(())
    }

    /// Toggle skills enabled for a workspace.
    pub fn set_skills_enabled(&mut self, id: &str, enabled: bool) -> Result<(), CodingError> {
        let workspace = self
            .workspaces
            .get_mut(id)
            .ok_or_else(|| CodingError::WorkspaceNotFound(id.to_string()))?;
        workspace.skills_enabled = enabled;
        workspace.updated_at();
        let clone = workspace.clone();
        Self::persist_workspace_to_store(self.store, &clone)?;
        Ok(())
    }

    /// Archive a workspace (soft delete, keeps data).
    pub fn archive_workspace(&mut self, id: &str) -> Result<(), CodingError> {
        let workspace = self
            .workspaces
            .get_mut(id)
            .ok_or_else(|| CodingError::WorkspaceNotFound(id.to_string()))?;
        workspace.state = WorkspaceState::Archived;
        workspace.updated_at();
        let clone = workspace.clone();
        Self::persist_workspace_to_store(self.store, &clone)?;
        Ok(())
    }

    /// Delete a workspace and its persisted row.
    pub fn delete_workspace(&mut self, id: &str) -> Result<Workspace, CodingError> {
        let workspace = self
            .workspaces
            .remove(id)
            .ok_or_else(|| CodingError::WorkspaceNotFound(id.to_string()))?;
        self.store.delete_workspace(id)?;
        Ok(workspace)
    }

    /// Load a workspace from storage into the cache.
    pub fn load_workspace(&mut self, id: &str) -> Result<Option<Workspace>, CodingError> {
        if let Some(workspace) = self.workspaces.get(id) {
            return Ok(Some(workspace.clone()));
        }
        if let Some(json) = self.store.load_workspace_json(id)? {
            let workspace: Workspace =
                serde_json::from_str(&json).map_err(|e| CodingError::Storage(e.to_string()))?;
            self.workspaces.insert(id.to_string(), workspace.clone());
            return Ok(Some(workspace));
        }
        Ok(None)
    }

    /// Serializes and persists a workspace to storage.
    fn persist_workspace_to_store(
        store: &mut ParchmentStore,
        workspace: &Workspace,
    ) -> Result<(), CodingError> {
        let workspace_json =
            serde_json::to_string(workspace).map_err(|e| CodingError::Storage(e.to_string()))?;
        store.upsert_workspace(
            &workspace.id,
            &workspace.name,
            &workspace.root_path,
            workspace.project_group_id.as_deref(),
            &workspace.repo_url.clone().unwrap_or_default(),
            &workspace.branch.clone().unwrap_or_default(),
            workspace.state.as_str(),
            &workspace.instructions_path.clone().unwrap_or_default(),
            workspace.skills_enabled,
            workspace.created_at_ms,
            workspace.updated_at_ms,
            &workspace_json,
        )?;
        Ok(())
    }

    // ── Project group management ─────────────────────────────────────────

    /// Create a new project group and persist it.
    pub fn create_project_group(
        &mut self,
        id: ProjectGroupId,
        name: String,
    ) -> Result<ProjectGroup, CodingError> {
        let mut group = ProjectGroup::new(id.clone(), name);
        group.updated_at();
        let group_json =
            serde_json::to_string(&group).map_err(|e| CodingError::Storage(e.to_string()))?;
        self.store.upsert_project_group(
            &group.id,
            &group.name,
            group.created_at_ms,
            group.updated_at_ms,
            &group_json,
        )?;
        Ok(group)
    }

    /// List all project group ids.
    pub fn list_project_groups(&self) -> Result<Vec<ProjectGroupId>, CodingError> {
        self.store
            .list_project_group_ids()
            .map_err(|e| CodingError::Storage(e.to_string()))
    }
}
