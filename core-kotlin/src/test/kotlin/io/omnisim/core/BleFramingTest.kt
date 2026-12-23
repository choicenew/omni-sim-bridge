/*
 * OmniSIM Bridge Source-Available Noncommercial License
 *
 * Copyright (c) 2026 OmniSIM Bridge Contributors
 */
package io.omnisim.core

import kotlin.test.Test
import kotlin.test.assertContentEquals
import kotlin.test.assertEquals
import kotlin.test.assertFailsWith
import kotlin.test.assertNotNull
import kotlin.test.assertNull

class BleFramingTest {
    @Test
    fun chunksAndReassemblesDefaultMtu() {
        val chunker = BleChunker(attMtu = 23)
        assertEquals(16, chunker.maxPayloadPerChunk)

        val payload = ByteArray(50) { (it * 3).toByte() }
        val chunks = chunker.chunkControl(payload, messageId = 7)
        assertEquals(4, chunks.size)

        val reassembler = BleReassembler()
        assertNull(reassembler.push(chunks[0]))
        assertNull(reassembler.push(chunks[2]))
        assertNull(reassembler.push(chunks[1]))
        // Duplicate chunk should be ignored safely
        assertNull(reassembler.push(chunks[1]))

        val result = reassembler.push(chunks[3])
        assertNotNull(result)
        assertEquals(BleChannel.CONTROL, result.channel)
        assertEquals(7, result.messageId)
        assertContentEquals(payload, result.payload)
        assertEquals(0, reassembler.pendingCount())
    }

    @Test
    fun singleChunkAudioFrameAndEmptyPayload() {
        val chunker = BleChunker(attMtu = 247)
        val audio = ByteArray(160) { it.toByte() }
        val chunks = chunker.chunkAudio(audio, messageId = 42)
        assertEquals(1, chunks.size)

        val reassembler = BleReassembler()
        val assembled = reassembler.push(chunks[0])
        assertNotNull(assembled)
        assertEquals(BleChannel.AUDIO, assembled.channel)
        assertEquals(42, assembled.messageId)
        assertContentEquals(audio, assembled.payload)

        val emptyChunks = chunker.chunkControl(ByteArray(0), messageId = 1)
        assertEquals(1, emptyChunks.size)
        val emptyAssembled = reassembler.push(emptyChunks[0])
        assertNotNull(emptyAssembled)
        assertEquals(0, emptyAssembled.payload.size)
    }

    @Test
    fun rejectsInvalidMtuAndShortChunk() {
        assertFailsWith<IllegalArgumentException> {
            BleChunker(attMtu = 7)
        }
        val reassembler = BleReassembler()
        assertFailsWith<IllegalArgumentException> {
            reassembler.push(byteArrayOf(0x01, 0x02))
        }
    }
}
