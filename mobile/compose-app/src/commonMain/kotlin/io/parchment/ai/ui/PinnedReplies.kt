package io.parchment.ai.ui

import io.parchment.ai.model.ChatSession

/** Long enough for two lines in the sidebar; chat stubs keep this much of each pinned reply. */
internal const val PIN_PREVIEW_CHARS = 280

internal data class PinnedReply(
    val sessionId: String,
    val sessionTitle: String,
    val nodeId: String,
    val preview: String
)

internal fun ChatSession.togglePinned(nodeId: String): ChatSession = copy(messages = messages.map { if (it.id == nodeId) it.copy(pinned = !it.pinned) else it })
