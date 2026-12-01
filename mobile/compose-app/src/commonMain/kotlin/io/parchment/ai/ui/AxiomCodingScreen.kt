package io.parchment.ai.ui

import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import io.parchment.ai.harness.CodingTaskSummary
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

/** Human-readable state label; the raw enum name is never shown. */
internal fun CodingTaskSummary.stateLabel(): String = when (state.uppercase()) {
    "PLANNING" -> Strings.axiomCodingStatePlanning
    "EXECUTING" -> Strings.axiomCodingStateExecuting
    "REVIEWING" -> Strings.axiomCodingStateReviewing
    "VERIFIED" -> Strings.axiomCodingStateVerified
    "COMPLETED" -> Strings.axiomCodingStateCompleted
    "FAILED" -> Strings.axiomCodingStateFailed
    "BLOCKED" -> Strings.axiomCodingStateBlocked
    "PAUSED" -> Strings.axiomCodingStatePaused
    else -> Strings.axiomCodingStatePending
}
