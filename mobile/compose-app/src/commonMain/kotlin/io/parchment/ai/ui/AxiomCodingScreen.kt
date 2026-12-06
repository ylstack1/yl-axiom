package io.parchment.ai.ui

import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import io.parchment.ai.strings.Strings

/**
 * New-task prompt for coding tasks. Uses the existing SepiaTextField and SepiaButton;
 * the create button stays disabled until a title is typed, so there is no dead control
 * and no empty task can be created.
 */
@Composable
internal fun AxiomNewTaskDialog(
    title: String,
    onTitleChange: (String) -> Unit,
    onCreate: () -> Unit,
    onDismiss: () -> Unit
) {
    ConfirmBackdrop(onDismiss) {
        SepiaConfirmationCard(
            title = Strings.axiomCodingNewTask,
            body = Strings.axiomCodingTaskGoal,
            options = {
                SepiaTextField(
                    value = title,
                    onValueChange = onTitleChange,
                    label = Strings.axiomCodingTaskTitle,
                    modifier = Modifier.fillMaxWidth()
                )
            }
        ) {
            SepiaButton(
                text = Strings.cancel,
                compact = true,
                style = SepiaButtonStyle.OUTLINE,
                onClick = onDismiss
            )
            SepiaButton(
                text = Strings.axiomCodingCreate,
                compact = true,
                style = SepiaButtonStyle.PRIMARY,
                onClick = onCreate,
                enabled = title.isNotBlank()
            )
        }
    }
}

/** Clone a git repository into a new coding workspace. */
@Composable
internal fun CloneFromGitDialog(
    url: String,
    onUrlChange: (String) -> Unit,
    branch: String,
    onBranchChange: (String) -> Unit,
    name: String,
    onNameChange: (String) -> Unit,
    path: String,
    onPathChange: (String) -> Unit,
    status: String?,
    gitAvailable: Boolean,
    onClone: () -> Unit,
    onDismiss: () -> Unit
) {
    val body = when {
        status != null -> status
        !gitAvailable -> Strings.axiomCodingGitNotAvailable
        else -> Strings.axiomCodingTaskGoal
    }
    ConfirmBackdrop(onDismiss) {
        SepiaConfirmationCard(
            title = Strings.axiomCodingClone,
            body = body,
            options = {
                SepiaTextField(
                    value = url,
                    onValueChange = onUrlChange,
                    label = Strings.axiomCodingCloneUrl,
                    modifier = Modifier.fillMaxWidth()
                )
                SepiaTextField(
                    value = branch,
                    onValueChange = onBranchChange,
                    label = Strings.axiomCodingCloneBranch,
                    modifier = Modifier.fillMaxWidth()
                )
                SepiaTextField(
                    value = name,
                    onValueChange = onNameChange,
                    label = Strings.axiomCodingCloneName,
                    modifier = Modifier.fillMaxWidth()
                )
                SepiaTextField(
                    value = path,
                    onValueChange = onPathChange,
                    label = Strings.axiomCodingClonePath,
                    modifier = Modifier.fillMaxWidth()
                )
            }
        ) {
            SepiaButton(
                text = Strings.cancel,
                compact = true,
                style = SepiaButtonStyle.OUTLINE,
                onClick = onDismiss
            )
            SepiaButton(
                text = Strings.axiomCodingCloneButton,
                compact = true,
                style = SepiaButtonStyle.PRIMARY,
                onClick = onClone,
                enabled = gitAvailable && url.isNotBlank() && name.isNotBlank() && path.isNotBlank() && status != Strings.axiomCodingCloneCloning
            )
        }
    }
}

/** Create a new coding workspace (local folder, not cloned from git). */
@Composable
internal fun NewWorkspaceDialog(
    name: String,
    onNameChange: (String) -> Unit,
    path: String,
    onPathChange: (String) -> Unit,
    projectGroup: String,
    onProjectGroupChange: (String) -> Unit,
    status: String?,
    onCreate: () -> Unit,
    onDismiss: () -> Unit
) {
    val body = when {
        status != null -> status
        else -> Strings.axiomCodingNewWorkspaceName
    }
    ConfirmBackdrop(onDismiss) {
        SepiaConfirmationCard(
            title = Strings.axiomCodingNewWorkspace,
            body = body,
            options = {
                SepiaTextField(
                    value = name,
                    onValueChange = onNameChange,
                    label = Strings.axiomCodingNewWorkspaceName,
                    modifier = Modifier.fillMaxWidth()
                )
                SepiaTextField(
                    value = path,
                    onValueChange = onPathChange,
                    label = Strings.axiomCodingNewWorkspacePath,
                    modifier = Modifier.fillMaxWidth()
                )
                SepiaTextField(
                    value = projectGroup,
                    onValueChange = onProjectGroupChange,
                    label = Strings.axiomCodingNewWorkspaceProjectGroup,
                    modifier = Modifier.fillMaxWidth()
                )
            }
        ) {
            SepiaButton(
                text = Strings.cancel,
                compact = true,
                style = SepiaButtonStyle.OUTLINE,
                onClick = onDismiss
            )
            SepiaButton(
                text = Strings.axiomCodingNewWorkspaceCreate,
                compact = true,
                style = SepiaButtonStyle.PRIMARY,
                onClick = onCreate,
                enabled = name.isNotBlank() && path.isNotBlank() && status != Strings.axiomCodingNewWorkspaceCreating
            )
        }
    }
}
