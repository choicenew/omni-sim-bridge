/*
 * OmniSIM Bridge Source-Available Noncommercial License
 *
 * Copyright (c) 2026 OmniSIM Bridge Contributors
 *
 * Permission is hereby granted, free of charge, to any person obtaining a copy
 * of this software and associated documentation files (the "Software"), to deal
 * in the Software without restriction, including without limitation the rights
 * to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
 * copies of the Software, and to permit persons to whom the Software is
 * furnished to do so, subject to the following conditions:
 *
 * The above copyright notice and this permission notice shall be included in all
 * copies or substantial portions of the Software.
 *
 * THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
 * IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
 * FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
 * AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
 * LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
 * OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
 * SOFTWARE.
 */
package io.omnisim.core

/**
 * Logical BLE GATT channel identifier carried in the chunk header.
 */
enum class BleChannel(val wireId: Byte) {
    CONTROL(0x01),
    AUDIO(0x02);

    companion object {
        fun fromWireId(id: Byte): BleChannel =
            entries.firstOrNull { it.wireId == id }
                ?: throw IllegalArgumentException("Unknown BLE channel id: $id")
    }
}

/**
 * Completed payload reassembled from one or more BLE GATT chunks.
 */
data class ReassembledBleFrame(
    val channel: BleChannel,
    val messageId: Int,
    val payload: ByteArray
) {
    override fun equals(other: Any?): Boolean {
        if (this === other) return true
        if (other !is ReassembledBleFrame) return false
        return channel == other.channel &&
            messageId == other.messageId &&
            payload.contentEquals(other.payload)
    }

    override fun hashCode(): Int {
        var result = channel.hashCode()
        result = 31 * result + messageId
        result = 31 * result + payload.contentHashCode()
        return result
    }
}

/**
 * MTU-aware chunking for BLE GATT control envelopes and audio frames.
 *
 * Wire format per chunk:
 *   [0] channel id (0x01 = CONTROL, 0x02 = AUDIO)
 *   [1] message id (0..255)
 *   [2] chunk index (0..totalChunks-1)
 *   [3] total chunks (1..255)
 *   [4..] payload slice
 */
class BleChunker(val attMtu: Int = DEFAULT_ATT_MTU) {
    val maxPayloadPerChunk: Int = attMtu - ATT_HEADER_BYTES - CHUNK_HEADER_BYTES

    init {
        require(maxPayloadPerChunk > 0) {
            "ATT MTU ($attMtu) is too small; minimum is ${ATT_HEADER_BYTES + CHUNK_HEADER_BYTES + 1}"
        }
    }

    fun chunkControl(payload: ByteArray, messageId: Int): List<ByteArray> =
        chunk(BleChannel.CONTROL, payload, messageId)

    fun chunkAudio(payload: ByteArray, messageId: Int): List<ByteArray> =
        chunk(BleChannel.AUDIO, payload, messageId)

    fun chunk(channel: BleChannel, payload: ByteArray, messageId: Int): List<ByteArray> {
        require(messageId in 0..255) { "messageId must be in 0..255, got $messageId" }
        val totalChunks = if (payload.isEmpty()) {
            1
        } else {
            (payload.size + maxPayloadPerChunk - 1) / maxPayloadPerChunk
        }
        require(totalChunks <= MAX_CHUNKS) {
            "Payload of ${payload.size} bytes requires $totalChunks chunks (max $MAX_CHUNKS at MTU=$attMtu)"
        }

        return List(totalChunks) { index ->
            val start = index * maxPayloadPerChunk
            val end = minOf(start + maxPayloadPerChunk, payload.size)
            val sliceLen = end - start
            val out = ByteArray(CHUNK_HEADER_BYTES + sliceLen)
            out[0] = channel.wireId
            out[1] = messageId.toByte()
            out[2] = index.toByte()
            out[3] = totalChunks.toByte()
            if (sliceLen > 0) {
                System.arraycopy(payload, start, out, CHUNK_HEADER_BYTES, sliceLen)
            }
            out
        }
    }

    companion object {
        const val DEFAULT_ATT_MTU = 23
        const val ATT_HEADER_BYTES = 3
        const val CHUNK_HEADER_BYTES = 4
        const val MAX_CHUNKS = 255
    }
}

/**
 * Reassembles MTU-sliced BLE GATT chunks back into complete frames.
 * Supports out-of-order chunk arrival and ignores duplicate chunks.
 */
class BleReassembler {
    private data class Key(val channel: BleChannel, val messageId: Int)

    private class Pending(val totalChunks: Int) {
        val parts = arrayOfNulls<ByteArray>(totalChunks)
        var receivedCount = 0
    }

    private val pending = mutableMapOf<Key, Pending>()

    fun push(chunk: ByteArray): ReassembledBleFrame? {
        require(chunk.size >= BleChunker.CHUNK_HEADER_BYTES) {
            "BLE chunk too short: ${chunk.size} bytes"
        }
        val channel = BleChannel.fromWireId(chunk[0])
        val messageId = chunk[1].toInt() and 0xFF
        val index = chunk[2].toInt() and 0xFF
        val total = chunk[3].toInt() and 0xFF
        require(total in 1..BleChunker.MAX_CHUNKS) { "Invalid totalChunks: $total" }
        require(index in 0 until total) { "Chunk index $index out of range for total $total" }

        val payloadSlice = chunk.copyOfRange(BleChunker.CHUNK_HEADER_BYTES, chunk.size)
        if (total == 1) {
            return ReassembledBleFrame(channel, messageId, payloadSlice)
        }

        val key = Key(channel, messageId)
        val entry = pending.getOrPut(key) { Pending(total) }
        require(entry.totalChunks == total) {
            "Mismatched totalChunks for $key: expected ${entry.totalChunks}, got $total"
        }
        if (entry.parts[index] == null) {
            entry.parts[index] = payloadSlice
            entry.receivedCount++
        }

        if (entry.receivedCount < entry.totalChunks) {
            return null
        }

        pending.remove(key)
        val totalBytes = entry.parts.sumOf { it!!.size }
        val assembled = ByteArray(totalBytes)
        var offset = 0
        for (part in entry.parts) {
            val bytes = part!!
            System.arraycopy(bytes, 0, assembled, offset, bytes.size)
            offset += bytes.size
        }
        return ReassembledBleFrame(channel, messageId, assembled)
    }

    fun pendingCount(): Int = pending.size

    fun reset() {
        pending.clear()
    }
}
