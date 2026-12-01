package io.parchment.ai.ui

import io.parchment.ai.model.AppStateSnapshot
import io.parchment.ai.model.ChatSession
import io.parchment.ai.model.MessageNode
import io.parchment.ai.model.MessageRole
import io.parchment.ai.model.MessageVariant
import io.parchment.ai.model.ProviderProfile
import io.parchment.ai.model.ProviderProtocol
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFalse
import kotlin.test.assertTrue

private val TEST_WHITESPACE = Regex("\\s+")

/** Test-only copy of the pinned-replies list builder. */
internal fun testPinnedReplies(sessions: List<ChatSession>, onlySessionId: String? = null): List<PinnedReply> = sessions
    .asSequence()
    .filter { onlySessionId == null || it.id == onlySessionId }
    .sortedByDescending { it.updatedAt }
    .flatMap { session ->
        session.messages.asSequence().filter { it.pinned }.map { node ->
            val preview = stripMarkdownToPlainText(node.activeVariant.content.take(PIN_PREVIEW_CHARS))
                .replace(TEST_WHITESPACE, " ")
                .trim()
            PinnedReply(session.id, session.title, nodeId = node.id, preview = preview.ifBlank { "Reply without text" })
        }
    }
    .toList()

class PinnedRepliesTest {
    private fun node(id: String, text: String, pinned: Boolean = false, role: MessageRole = MessageRole.ASSISTANT) = MessageNode(id = id, role = role, variants = listOf(MessageVariant(id = "v-$id", content = text)), pinned = pinned)

    private fun chat(id: String, updatedAt: Long, vararg messages: MessageNode) = ChatSession(id = id, title = "Chat $id", createdAt = 1L, updatedAt = updatedAt, profileId = "profile", messages = messages.toList())

    @Test
    fun aStoredChatStillListsItsPinsWithoutBeingLoaded() {
        val full = chat(
            "a",
            5L,
            node("q1", "question", role = MessageRole.USER),
            node("r1", "**Pinned** answer with `code` " + "and more ".repeat(60), pinned = true),
            node("q2", "another question", role = MessageRole.USER),
            node("r2", "last answer")
        )
        val stub = dehydrateChatSessionToCompactStub(full)

        assertTrue(stub.isCompactStub)
        assertTrue(testPinnedReplies(listOf(full)) == testPinnedReplies(listOf(stub)))
        assertEquals("r1", testPinnedReplies(listOf(stub)).single().nodeId)
        assertTrue(testPinnedReplies(listOf(stub)).single().preview.startsWith("Pinned answer with code"))
        assertEquals(full.messages.size, stub.displayMessageCount)
        assertEquals(2, stub.messages.size)
        assertEquals(stub.messages.size, stub.messages.map { it.id }.toSet().size)
    }

    @Test
    fun unpinnedMessagesSaveExactlyAsBefore() {
        val plain = compactStateJson.encodeToString(MessageNode.serializer(), node("n", "text"))
        assertFalse("pinned" in plain)

        val pinned = compactStateJson.encodeToString(MessageNode.serializer(), node("n", "text", pinned = true))
        assertTrue("\"pinned\":true" in pinned)
        assertTrue(compactStateJson.decodeFromString(MessageNode.serializer(), pinned).pinned)
        assertFalse("goalTracker" in plain)
        assertFalse("includedInContext" in plain)
    }

    @Test
    fun compactStateJsonPreservesExplicitChainingAcrossLegacyMigration() {
        val state = AppStateSnapshot(
            profiles = listOf(
                ProviderProfile(
                    id = "prof-custom-chain",
                    name = "Custom Chain",
                    protocol = ProviderProtocol.OPENAI_RESPONSES,
                    useStatefulChaining = true,
                    storeServerSide = false
                )
            )
        )
        val encoded = compactStateJson.encodeToString(AppStateSnapshot.serializer(), state)
        assertTrue("\"storeServerSide\":false" in encoded)
        assertTrue("\"providerStorageReset\":true" in encoded)
        val migrated = migrateLegacyProviderJson(encoded)
        val decoded = compactStateJson.decodeFromString(AppStateSnapshot.serializer(), migrated)
        assertTrue(decoded.profiles.single().useStatefulChaining)
        assertFalse(decoded.profiles.single().storeServerSide)
    }

    @Test
    fun pinsListNewestChatFirstInMessageOrderAndToggle() {
        val older = chat("old", 1L, node("o1", "old pin", pinned = true))
        val newer = chat("new", 9L, node("n1", "first", pinned = true), node("n2", "unpinned"), node("n3", "third", pinned = true))

        assertEquals(listOf("n1", "n3", "o1"), testPinnedReplies(listOf(older, newer)).map { it.nodeId })
        assertEquals(listOf("o1"), testPinnedReplies(listOf(older, newer), onlySessionId = "old").map { it.nodeId })

        val toggled = newer.togglePinned("n2").togglePinned("n1")
        assertEquals(listOf("n2", "n3"), testPinnedReplies(listOf(toggled)).map { it.nodeId })
    }
}
