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

class VowlanFramingTest {
    private val key = "super-secret-vowlan-hmac-key".toByteArray()

    @Test
    fun encodeDecodeRoundTrip() {
        val payload = "omnisim-vowlan-audio-frame".toByteArray()
        val frame = VowlanFraming.encode(payload, key)
        assertEquals(
            VowlanFraming.LENGTH_PREFIX_BYTES + payload.size + VowlanFraming.HMAC_BYTES,
            frame.size
        )
        val decoded = VowlanFraming.decode(frame, key)
        assertContentEquals(payload, decoded)
    }

    @Test
    fun tamperedPayloadFailsAuthentication() {
        val payload = "sensitive-control".toByteArray()
        val frame = VowlanFraming.encode(payload, key)
        frame[VowlanFraming.LENGTH_PREFIX_BYTES] = (frame[VowlanFraming.LENGTH_PREFIX_BYTES].toInt() xor 0xFF).toByte()

        assertFailsWith<SecurityException> {
            VowlanFraming.decode(frame, key)
        }
    }

    @Test
    fun streamingDecoderHandlesSplitAndCoalescedFrames() {
        val p1 = "first".toByteArray()
        val p2 = "second-frame-payload".toByteArray()
        val f1 = VowlanFraming.encode(p1, key)
        val f2 = VowlanFraming.encode(p2, key)
        val stream = f1 + f2

        val decoder = VowlanFrameDecoder(key)
        val out = mutableListOf<ByteArray>()
        out.addAll(decoder.feed(stream.copyOfRange(0, 7)))
        assertEquals(0, out.size)

        out.addAll(decoder.feed(stream.copyOfRange(7, f1.size + 5)))
        assertEquals(1, out.size)
        assertContentEquals(p1, out[0])

        out.addAll(decoder.feed(stream.copyOfRange(f1.size + 5, stream.size)))
        assertEquals(2, out.size)
        assertContentEquals(p2, out[1])
        assertEquals(0, decoder.bufferedBytes())
    }
}
