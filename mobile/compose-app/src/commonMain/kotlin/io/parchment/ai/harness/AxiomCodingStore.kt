@file:Suppress("DEAD_CODE")

package io.parchment.ai.harness

import io.parchment.ai.platform.PlatformStorage
import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import java.io.File

/**
 * A coding task as the UI sees it. This is a view model over the Rust
 * `parchment-coding` task record; the engine and its rules stay in Rust.
 */
@Serializable
data class CodingTaskSummary(
    val id: String,
    val title: String,
    val description: String = "",
    val state: String = "PENDING",
    val workspacePath: String = "",
    val createdAtMs: Long = 0L,
    val updatedAtMs: Long = 0L
)

/**
 * Thin Kotlin access to the coding-task store.
 *
 * JSON encoding/decoding lives here (commonMain, kotlinx.serialization). The
 * native JNI calls are delegated to `PlatformStorage` (expect/actual), whose
 * Android actual talks to Rust `parchment-core` via `ParchmentNativeCore`.
 * Planning, TDD phases, hooks, verification and recovery all live in Rust.
 */
object AxiomCodingStore {
    private val json = Json {
        ignoreUnknownKeys = true
        encodeDefaults = true
        prettyPrint = false
    }

    /**
     * Creates a task with a generated id and returns its summary, or null when
     * the native store rejected the write.
     */
    fun createTask(
        storageDir: File,
        title: String,
        description: String,
        workspacePath: String,
        ownerSessionId: String
    ): CodingTaskSummary? {
        val now = System.currentTimeMillis()
        val id = "task-$now"
        val task = CodingTaskSummary(
            id = id,
            title = title,
            description = description,
            state = "PENDING",
            workspacePath = workspacePath,
            createdAtMs = now,
            updatedAtMs = now
        )
        val raw = runCatching { json.encodeToString(task) }.getOrNull() ?: return null
        val saved = PlatformStorage.saveCodingTaskJson(storageDir, raw)
        return if (saved) task else null
    }

    fun runTurn(
        storageDir: File,
        taskId: String,
        subtaskId: String,
        content: String,
        toolCallsExecuted: Int,
    ): String = PlatformStorage.runTurn(storageDir, taskId, subtaskId, content, toolCallsExecuted)
}

/** A coding workspace: one folder, one agent context, one persistent coding chat. */
@Serializable
data class WorkspaceSummary(
    val id: String,
    val name: String,
    val rootPath: String,
    val projectGroupId: String? = null,
    val repoUrl: String? = null,
    val branch: String? = null,
    val state: String = "ACTIVE",
    val instructionsPath: String? = null,
    val skillsEnabled: Boolean = true,
    val createdAtMs: Long = 0L,
    val updatedAtMs: Long = 0L
)

/** A group of workspaces that share a project tree. */
@Serializable
data class ProjectGroupSummary(
    val id: String,
    val name: String,
    val workspaceIds: List<String> = emptyList(),
    val createdAtMs: Long = 0L,
    val updatedAtMs: Long = 0L
)

/** Thin Kotlin access to the coding workspace store. */
@Suppress("DEAD_CODE")
object AxiomCodingWorkspaceStore {
    private val json = Json {
        ignoreUnknownKeys = true
        encodeDefaults = true
        prettyPrint = false
    }

    /** All workspaces, newest first. */
    fun listWorkspaces(): List<WorkspaceSummary> {
        val ids = PlatformStorage.listWorkspaces()
        return ids.mapNotNull { id ->
            val raw = PlatformStorage.loadWorkspaceJson(id) ?: return@mapNotNull null
            runCatching { json.decodeFromString<WorkspaceSummary>(raw) }.getOrNull()
        }
    }

    /** Create a new workspace and persist it. Returns null on failure. */
    fun createWorkspace(
        id: String,
        name: String,
        rootPath: String,
        projectGroupId: String? = null,
    ): WorkspaceSummary? {
        val now = System.currentTimeMillis()
        val ws = WorkspaceSummary(
            id = id,
            name = name,
            rootPath = rootPath,
            projectGroupId = projectGroupId,
            createdAtMs = now,
            updatedAtMs = now,
        )
        val raw = runCatching { json.encodeToString(ws) }.getOrNull() ?: return null
        val saved = PlatformStorage.saveWorkspaceJson(id, raw)
        return if (saved) ws else null
    }

    /** Load a workspace by id. */
    fun loadWorkspace(workspaceId: String): WorkspaceSummary? {
        val raw = PlatformStorage.loadWorkspaceJson(workspaceId) ?: return null
        return runCatching { json.decodeFromString<WorkspaceSummary>(raw) }.getOrNull()
    }

    /** Update a workspace's fields. Returns the updated summary or null. */
    fun updateWorkspace(
        workspaceId: String,
        name: String? = null,
        repoUrl: String? = null,
        branch: String? = null,
        instructionsPath: String? = null,
        skillsEnabled: Boolean? = null,
        state: String? = null,
    ): WorkspaceSummary? {
        val existing = loadWorkspace(workspaceId) ?: return null
        val updated = existing.copy(
            name = name ?: existing.name,
            repoUrl = repoUrl ?: existing.repoUrl,
            branch = branch ?: existing.branch,
            instructionsPath = instructionsPath ?: existing.instructionsPath,
            skillsEnabled = skillsEnabled ?: existing.skillsEnabled,
            state = state ?: existing.state,
            updatedAtMs = System.currentTimeMillis(),
        )
        val raw = runCatching { json.encodeToString(updated) }.getOrNull() ?: return null
        val saved = PlatformStorage.saveWorkspaceJson(workspaceId, raw)
        return if (saved) updated else null
    }

    /** Delete a workspace. */
    fun deleteWorkspace(workspaceId: String): Boolean = PlatformStorage.deleteWorkspace(workspaceId)

    /** All project groups. */
    fun listProjectGroups(): List<ProjectGroupSummary> {
        val ids = PlatformStorage.listProjectGroups()
        return ids.mapNotNull { id ->
            val raw = PlatformStorage.loadProjectGroupJson(id) ?: return@mapNotNull null
            runCatching { json.decodeFromString<ProjectGroupSummary>(raw) }.getOrNull()
        }
    }

    /** Create a new project group. */
    fun createProjectGroup(id: String, name: String): ProjectGroupSummary? {
        val now = System.currentTimeMillis()
        val group = ProjectGroupSummary(
            id = id,
            name = name,
            createdAtMs = now,
            updatedAtMs = now,
        )
        val raw = runCatching { json.encodeToString(group) }.getOrNull() ?: return null
        val saved = PlatformStorage.saveProjectGroupJson(id, raw)
        return if (saved) group else null
    }

    /** Add a workspace to a project group. */
    fun addWorkspaceToGroup(groupId: String, workspaceId: String): Boolean {
        val group = listProjectGroups().find { it.id == groupId } ?: return false
        val updated = group.copy(
            workspaceIds = (group.workspaceIds + workspaceId).distinct(),
            updatedAtMs = System.currentTimeMillis(),
        )
        val raw = runCatching { json.encodeToString(updated) }.getOrNull() ?: return false
        return PlatformStorage.saveProjectGroupJson(groupId, raw)
    }
}

/** Git credential kind: HTTPS username/token or SSH private key. */
@Serializable
sealed interface GitCredential {
    val id: String
    val name: String
    val createdAtMs: Long
    val updatedAtMs: Long
}

@Serializable
@SerialName("https")
data class GitHttpsCredential(
    override val id: String,
    override val name: String,
    val username: String,
    /** Personal access token or password. Stored encrypted on disk. */
    val token: String,
    override val createdAtMs: Long = System.currentTimeMillis(),
    override val updatedAtMs: Long = System.currentTimeMillis(),
) : GitCredential

@Serializable
@SerialName("ssh")
data class GitSshCredential(
    override val id: String,
    override val name: String,
    /** Path to the private key file on the device. */
    val privateKeyPath: String,
    /** Optional passphrase for the private key. */
    val passphrase: String? = null,
    override val createdAtMs: Long = System.currentTimeMillis(),
    override val updatedAtMs: Long = System.currentTimeMillis(),
) : GitCredential

/** Thin Kotlin access to the git credential store. Credentials are stored encrypted on disk. */
@Suppress("DEAD_CODE")
object AxiomCodingGitCredentialStore {
    private val json = Json {
        ignoreUnknownKeys = true
        encodeDefaults = true
        prettyPrint = false
    }

    /** All saved credentials. */
    fun listCredentials(): List<GitCredential> {
        val ids = PlatformStorage.listGitCredentials()
        return ids.mapNotNull { id ->
            val raw = PlatformStorage.loadGitCredentialJson(id) ?: return@mapNotNull null
            decodeCredential(raw)
        }
    }

    private fun decodeCredential(raw: String): GitCredential? = runCatching {
        val elem = json.parseToJsonElement(raw)
        if (elem !is JsonObject) return@runCatching null
        val kind = (elem["kind"] as? JsonPrimitive)?.content
        when (kind) {
            "https" -> json.decodeFromString<GitHttpsCredential>(raw)
            "ssh" -> json.decodeFromString<GitSshCredential>(raw)
            else -> null
        }
    }.getOrNull()

    /** Save a credential. Returns the saved credential or null on failure. */
    fun saveCredential(credential: GitCredential): GitCredential? {
        val now = System.currentTimeMillis()
        val updated = when (credential) {
            is GitHttpsCredential -> credential.copy(updatedAtMs = now)
            is GitSshCredential -> credential.copy(updatedAtMs = now)
        }
        val raw = runCatching { json.encodeToString(updated) }.getOrNull() ?: return null
        val saved = PlatformStorage.saveGitCredentialJson(updated.id, raw)
        return if (saved) updated else null
    }

    /** Load a credential by id. */
    fun loadCredential(credentialId: String): GitCredential? {
        val raw = PlatformStorage.loadGitCredentialJson(credentialId) ?: return null
        return decodeCredential(raw)
    }

    /** Delete a credential by id. */
    fun deleteCredential(credentialId: String): Boolean = PlatformStorage.deleteGitCredential(credentialId)

    /** Test a credential against a repo URL (lists remote refs without cloning). */
    fun testCredential(url: String, credential: GitCredential?): Boolean = runCatching {
        PlatformStorage.testGitCredential(url, credential)
    }.getOrDefault(false)
}
