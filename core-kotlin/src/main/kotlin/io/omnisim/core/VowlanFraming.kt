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

import java.io.ByteArrayOutputStream
import java.nio.ByteBuffer
import java.security.MessageDigest
import javax.crypto.Mac
import javax.crypto.spec.SecretKeySpec

/**
 * Length-prefixed TCP/TLS framing with HMAC-SHA256 frame authentication
 * for VoWLAN (LAN / Hotspot / Tailscale) direct mode.
 *
 * Wire format:
 *   [0..3]                 4-byte big-endian unsigned payload length (N)
 *   [4 .. 4+N-1]           payload bytes
 *   [4+N .. 4+N+31]        HMAC-SHA256(key, lengthBytes || payload)
 */
object VowlanFraming {
    const val LENGTH_PREFIX_BYTES = 4
    const val HMAC_BYTES = 32
    const val DEFAULT_MAX_FRAME_BYTES = 1024 * 1024 // 1 MiB

    fun encode(
        payload: ByteArray,
        hmacKey: ByteArray,
        maxFrameBytes: Int = DEFAULT_MAX_FRAME_BYTES
    ): ByteArray {
        require(hmacKey.isNotEmpty()) { "HMAC key must not be empty" }
        require(payload.size <= maxFrameBytes) {
            "Payload size ${payload.size} exceeds maxFrameBytes $maxFrameBytes"
        }

        val lengthBytes = ByteBuffer.allocate(LENGTH_PREFIX_BYTES).putInt(payload.size).array()
        val mac = computeHmac(hmacKey, lengthBytes, payload)

        val out = ByteArray(LENGTH_PREFIX_BYTES + payload.size + HMAC_BYTES)
        System.arraycopy(lengthBytes, 0, out, 0, LENGTH_PREFIX_BYTES)
        System.arraycopy(payload, 0, out, LENGTH_PREFIX_BYTES, payload.size)
        System.arraycopy(mac, 0, out, LENGTH_PREFIX_BYTES + payload.size, HMAC_BYTES)
        return out
    }

    fun decode(
        frame: ByteArray,
        hmacKey: ByteArray,
        maxFrameBytes: Int = DEFAULT_MAX_FRAME_BYTES
    ): ByteArray {
        require(hmacKey.isNotEmpty()) { "HMAC key must not be empty" }
        require(frame.size >= LENGTH_PREFIX_BYTES + HMAC_BYTES) {
            "Frame too short: ${frame.size} bytes"
        }

        val payloadLen = ByteBuffer.wrap(frame, 0, LENGTH_PREFIX_BYTES).int
        require(payloadLen in 0..maxFrameBytes) {
            "Invalid frame payload length: $payloadLen"
        }
        val expectedSize = LENGTH_PREFIX_BYTES + payloadLen + HMAC_BYTES
        require(frame.size == expectedSize) {
            "Frame size mismatch: expected $expectedSize, got ${frame.size}"
        }

        val lengthBytes = frame.copyOfRange(0, LENGTH_PREFIX_BYTES)
        val payload = frame.copyOfRange(LENGTH_PREFIX_BYTES, LENGTH_PREFIX_BYTES + payloadLen)
        val providedMac = frame.copyOfRange(LENGTH_PREFIX_BYTES + payloadLen, expectedSize)
        val expectedMac = computeHmac(hmacKey, lengthBytes, payload)

        if (!MessageDigest.isEqual(providedMac, expectedMac)) {
            throw SecurityException("VoWLAN frame HMAC-SHA256 verification failed")
        }
        return payload
    }

    internal fun computeHmac(key: ByteArray, lengthBytes: ByteArray, payload: ByteArray): ByteArray {
        val mac = Mac.getInstance("HmacSHA256")
        mac.init(SecretKeySpec(key, "HmacSHA256"))
        mac.update(lengthBytes)
        mac.update(payload)
        return mac.doFinal()
    }
}

/**
 * Streaming decoder for TCP/TLS byte streams carrying VoWLAN length-prefixed HMAC-authenticated frames.
 */
class VowlanFrameDecoder(
    private val hmacKey: ByteArray,
    private val maxFrameBytes: Int = VowlanFraming.DEFAULT_MAX_FRAME_BYTES
) {
    private val buffer = ByteArrayOutputStream()

    init {
        require(hmacKey.isNotEmpty()) { "HMAC key must not be empty" }
    }

    fun feed(chunk: ByteArray): List<ByteArray> {
        if (chunk.isNotEmpty()) {
            buffer.write(chunk)
        }
        val frames = mutableListOf<ByteArray>()
        var data = buffer.toByteArray()
        var offset = 0

        while (data.size - offset >= VowlanFraming.LENGTH_PREFIX_BYTES) {
            val payloadLen = ByteBuffer.wrap(data, offset, VowlanFraming.LENGTH_PREFIX_BYTES).int
            require(payloadLen in 0..maxFrameBytes) {
                "Invalid frame payload length: $payloadLen"
            }
            val totalFrameLen = VowlanFraming.LENGTH_PREFIX_BYTES + payloadLen + VowlanFraming.HMAC_BYTES
            if (data.size - offset < totalFrameLen) {
                break
            }
            val frame = data.copyOfRange(offset, offset + totalFrameLen)
            frames.add(VowlanFraming.decode(frame, hmacKey, maxFrameBytes))
            offset += totalFrameLen
        }

        buffer.reset()
        if (offset < data.size) {
            buffer.write(data, offset, data.size - offset)
        }
        return frames
    }

    fun bufferedBytes(): Int = buffer.size()

    fun reset() {
        buffer.reset()
    }
}
