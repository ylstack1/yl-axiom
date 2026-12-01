//! Workspace and project-group domain models for Axiom Coding.
//!
//! A Workspace is a folder (local, git-cloned, SSH, or Android SAF) with its
//! own persistent coding chat. A ProjectGroup groups workspaces together so
//! several chats can share a project tree. This is the core unit of
//! autonomous coding — not a ticket-style task.

use std::collections::BTreeMap;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Current time in milliseconds since the Unix epoch.
fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

/// Opaque workspace handle.
pub type WorkspaceId = String;
/// Opaque project-group handle.
pub type ProjectGroupId = String;

/// A persistent coding workspace: one folder, one agent context, one chat.
///
/// The workspace is the primary unit of coding work. Each workspace has its
/// own filesystem root, optional git remote, per-workspace instructions
/// (AGENTS.md style), skills library, and a dedicated coding chat session.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Workspace {
    pub id: WorkspaceId,
    pub name: String,
    pub root_path: String,
    pub project_group_id: Option<ProjectGroupId>,
    pub repo_url: Option<String>,
    pub branch: Option<String>,
    pub state: WorkspaceState,
    pub instructions_path: Option<String>,
    pub skills_enabled: bool,
    pub created_at_ms: i64,
    pub updated_at_ms: i64,
}

impl Workspace {
    pub fn new(
        id: WorkspaceId,
        name: String,
        root_path: String,
        project_group_id: Option<ProjectGroupId>,
    ) -> Self {
        let now = now_ms();
        Self {
            id,
            name,
            root_path,
            project_group_id,
            repo_url: None,
            branch: None,
            state: WorkspaceState::Active,
            instructions_path: None,
            skills_enabled: true,
            created_at_ms: now,
            updated_at_ms: now,
        }
    }

    /// Returns true if the workspace root path exists on disk.
    pub fn root_exists(&self) -> bool {
        Path::new(&self.root_path).exists()
    }

    pub fn updated_at(&mut self) {
        self.updated_at_ms = now_ms();
    }
}

/// Workspace lifecycle states.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum WorkspaceState {
    #[default]
    Active,
    Archived,
    Cloning,
    Error,
}

impl WorkspaceState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Active => "ACTIVE",
            Self::Archived => "ARCHIVED",
            Self::Cloning => "CLONING",
            Self::Error => "ERROR",
        }
    }
}

/// A group of workspaces that share a project tree.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectGroup {
    pub id: ProjectGroupId,
    pub name: String,
    pub workspace_ids: Vec<WorkspaceId>,
    pub created_at_ms: i64,
    pub updated_at_ms: i64,
}

impl ProjectGroup {
    pub fn new(id: ProjectGroupId, name: String) -> Self {
        let now = now_ms();
        Self {
            id,
            name,
            workspace_ids: Vec::new(),
            created_at_ms: now,
            updated_at_ms: now,
        }
    }

    pub fn add_workspace(&mut self, workspace_id: WorkspaceId) {
        if !self.workspace_ids.contains(&workspace_id) {
            self.workspace_ids.push(workspace_id);
        }
        self.updated_at_ms = now_ms();
    }

    pub fn remove_workspace(&mut self, workspace_id: &str) {
        self.workspace_ids.retain(|id| id != workspace_id);
        self.updated_at_ms = now_ms();
    }

    pub fn updated_at(&mut self) {
        self.updated_at_ms = now_ms();
    }
}

/// Errors from workspace operations.
#[derive(Debug, Error)]
pub enum WorkspaceError {
    #[error("workspace not found: {0}")]
    WorkspaceNotFound(WorkspaceId),
    #[error("project group not found: {0}")]
    ProjectGroupNotFound(ProjectGroupId),
    #[error("workspace already exists: {0}")]
    WorkspaceAlreadyExists(WorkspaceId),
    #[error("invalid root path: {0}")]
    InvalidRootPath(String),
    #[error("storage: {0}")]
    Storage(String),
}

/// Workspace manager: CRUD for workspaces and project groups.
///
/// Thin layer over storage. Does not duplicate the agent loop or tool
/// dispatch — those live in `CodingTaskCoordinator` and `AgentTurnRunner`.
pub struct WorkspaceManager {
    workspaces: BTreeMap<WorkspaceId, Workspace>,
    groups: BTreeMap<ProjectGroupId, ProjectGroup>,
    default_group_id: Option<ProjectGroupId>,
}

impl Default for WorkspaceManager {
    fn default() -> Self {
        Self::new()
    }
}

impl WorkspaceManager {
    pub fn new() -> Self {
        Self {
            workspaces: BTreeMap::new(),
            groups: BTreeMap::new(),
            default_group_id: None,
        }
    }

    /// Returns all workspaces, newest first.
    pub fn workspaces(&self) -> impl Iterator<Item = &Workspace> {
        let mut list: Vec<&Workspace> = self.workspaces.values().collect();
        list.sort_by_key(|w| std::cmp::Reverse(w.updated_at_ms));
        list.into_iter()
    }

    /// Returns all project groups.
    pub fn groups(&self) -> impl Iterator<Item = &ProjectGroup> {
        self.groups.values()
    }

    /// Returns the default project group, or the first group if none set.
    pub fn default_group(&self) -> Option<&ProjectGroup> {
        self.default_group_id
            .as_ref()
            .and_then(|id| self.groups.get(id))
            .or_else(|| self.groups.values().next())
    }

    /// Get a workspace by id.
    pub fn get_workspace(&self, id: &str) -> Option<&Workspace> {
        self.workspaces.get(id)
    }

    /// Get a project group by id.
    pub fn get_group(&self, id: &str) -> Option<&ProjectGroup> {
        self.groups.get(id)
    }

    /// Create a new workspace and optionally add it to the default group.
    pub fn create_workspace(
        &mut self,
        id: WorkspaceId,
        name: String,
        root_path: String,
        project_group_id: Option<ProjectGroupId>,
    ) -> Result<Workspace, WorkspaceError> {
        if self.workspaces.contains_key(&id) {
            return Err(WorkspaceError::WorkspaceAlreadyExists(id));
        }
        if !Path::new(&root_path).exists() {
            return Err(WorkspaceError::InvalidRootPath(root_path));
        }

        let group_id = project_group_id.or_else(|| self.default_group_id.clone());
        let mut workspace = Workspace::new(id.clone(), name, root_path.clone(), group_id.clone());

        // If a repo_url is inferred later, set_state can update it.
        if let Some(gid) = &group_id
            && let Some(group) = self.groups.get_mut(gid)
        {
            group.add_workspace(id.clone());
        }
        workspace.updated_at();
        self.workspaces.insert(id.clone(), workspace.clone());
        Ok(workspace)
    }

    /// Create a new project group.
    pub fn create_group(
        &mut self,
        id: ProjectGroupId,
        name: String,
    ) -> Result<ProjectGroup, WorkspaceError> {
        if self.groups.contains_key(&id) {
            return Err(WorkspaceError::ProjectGroupNotFound(id));
        }
        let group = ProjectGroup::new(id.clone(), name);
        self.groups.insert(id.clone(), group.clone());
        if self.default_group_id.is_none() {
            self.default_group_id = Some(id);
        }
        Ok(group)
    }

    /// Set the default project group.
    pub fn set_default_group(&mut self, id: &str) -> Result<(), WorkspaceError> {
        if !self.groups.contains_key(id) {
            return Err(WorkspaceError::ProjectGroupNotFound(id.to_string()));
        }
        self.default_group_id = Some(id.to_string());
        Ok(())
    }

    /// Update a workspace's fields.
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
    ) -> Result<Workspace, WorkspaceError> {
        let workspace = self
            .workspaces
            .get_mut(id)
            .ok_or_else(|| WorkspaceError::WorkspaceNotFound(id.to_string()))?;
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
        Ok(workspace.clone())
    }

    /// Delete a workspace and remove it from all groups.
    pub fn delete_workspace(&mut self, id: &str) -> Result<Workspace, WorkspaceError> {
        let workspace = self
            .workspaces
            .remove(id)
            .ok_or_else(|| WorkspaceError::WorkspaceNotFound(id.to_string()))?;
        for group in self.groups.values_mut() {
            group.remove_workspace(id);
        }
        Ok(workspace)
    }

    /// Archive a workspace (soft delete, keeps data).
    pub fn archive_workspace(&mut self, id: &str) -> Result<(), WorkspaceError> {
        let workspace = self
            .workspaces
            .get_mut(id)
            .ok_or_else(|| WorkspaceError::WorkspaceNotFound(id.to_string()))?;
        workspace.state = WorkspaceState::Archived;
        workspace.updated_at();
        Ok(())
    }

    /// Set a workspace's git remote and branch.
    pub fn set_git_remote(
        &mut self,
        id: &str,
        repo_url: String,
        branch: Option<String>,
    ) -> Result<(), WorkspaceError> {
        let workspace = self
            .workspaces
            .get_mut(id)
            .ok_or_else(|| WorkspaceError::WorkspaceNotFound(id.to_string()))?;
        workspace.repo_url = Some(repo_url);
        workspace.branch = branch;
        workspace.updated_at();
        Ok(())
    }

    /// Set per-workspace instructions path (AGENTS.md style).
    pub fn set_instructions_path(
        &mut self,
        id: &str,
        path: Option<String>,
    ) -> Result<(), WorkspaceError> {
        let workspace = self
            .workspaces
            .get_mut(id)
            .ok_or_else(|| WorkspaceError::WorkspaceNotFound(id.to_string()))?;
        workspace.instructions_path = path;
        workspace.updated_at();
        Ok(())
    }

    /// Toggle skills enabled for a workspace.
    pub fn set_skills_enabled(&mut self, id: &str, enabled: bool) -> Result<(), WorkspaceError> {
        let workspace = self
            .workspaces
            .get_mut(id)
            .ok_or_else(|| WorkspaceError::WorkspaceNotFound(id.to_string()))?;
        workspace.skills_enabled = enabled;
        workspace.updated_at();
        Ok(())
    }

    /// Find workspaces belonging to a project group.
    pub fn workspaces_in_group(&self, group_id: &str) -> Option<impl Iterator<Item = &Workspace>> {
        let group = self.groups.get(group_id)?;
        Some(
            group
                .workspace_ids
                .iter()
                .filter_map(move |id| self.workspaces.get(id)),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn workspace_create_and_list() {
        let tmp = std::env::temp_dir().join("axiom-test-ws-1");
        std::fs::create_dir_all(&tmp).unwrap();
        let mut mgr = WorkspaceManager::new();
        let ws = mgr
            .create_workspace(
                "ws-1".into(),
                "My Project".into(),
                tmp.to_string_lossy().to_string(),
                None,
            )
            .unwrap();
        assert_eq!(ws.name, "My Project");
        assert_eq!(ws.state, WorkspaceState::Active);
        assert!(ws.skills_enabled);

        let list: Vec<&Workspace> = mgr.workspaces().collect();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].id, "ws-1");
    }

    #[test]
    fn project_group_and_workspace() {
        let tmp1 = std::env::temp_dir().join("axiom-test-proj1");
        let tmp2 = std::env::temp_dir().join("axiom-test-proj2");
        std::fs::create_dir_all(&tmp1).unwrap();
        std::fs::create_dir_all(&tmp2).unwrap();
        let mut mgr = WorkspaceManager::new();
        mgr.create_group("g-1".into(), "Group A".into()).unwrap();
        mgr.create_workspace(
            "ws-1".into(),
            "Proj 1".into(),
            tmp1.to_string_lossy().to_string(),
            Some("g-1".into()),
        )
        .unwrap();
        mgr.create_workspace(
            "ws-2".into(),
            "Proj 2".into(),
            tmp2.to_string_lossy().to_string(),
            Some("g-1".into()),
        )
        .unwrap();

        let group_ws: Vec<&Workspace> = mgr.workspaces_in_group("g-1").unwrap().collect();
        assert_eq!(group_ws.len(), 2);
    }

    #[test]
    fn archive_and_delete() {
        let tmp = std::env::temp_dir().join("axiom-test-temp");
        std::fs::create_dir_all(&tmp).unwrap();
        let mut mgr = WorkspaceManager::new();
        mgr.create_workspace(
            "ws-1".into(),
            "Temp".into(),
            tmp.to_string_lossy().to_string(),
            None,
        )
        .unwrap();
        mgr.archive_workspace("ws-1").unwrap();
        assert_eq!(
            mgr.get_workspace("ws-1").unwrap().state,
            WorkspaceState::Archived
        );

        let deleted = mgr.delete_workspace("ws-1").unwrap();
        assert_eq!(deleted.id, "ws-1");
        assert!(mgr.get_workspace("ws-1").is_none());
    }

    #[test]
    fn default_group_is_first_created() {
        let mut mgr = WorkspaceManager::new();
        mgr.create_group("g-1".into(), "First".into()).unwrap();
        mgr.create_group("g-2".into(), "Second".into()).unwrap();
        assert_eq!(mgr.default_group().unwrap().name, "First");
    }
}
