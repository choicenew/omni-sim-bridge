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
 * Maps OmniSIM unified control envelopes to standard SIP requests/responses and vice versa.
 */
data class SipMessage(
    val method: String,
    val requestUri: String,
    val headers: Map<String, String>,
    val body: String = "",
    val statusCode: Int? = null,
    val reasonPhrase: String? = null
) {
    /**
     * Serializes this SIP request or response into standard CRLF-delimited wire format.
     */
    fun format(): String {
        val sb = StringBuilder()
        if (statusCode != null) {
            val reason = reasonPhrase ?: "OK"
            sb.append("SIP/2.0 ").append(statusCode).append(' ').append(reason).append("\r\n")
        } else {
            sb.append(method.uppercase()).append(' ').append(requestUri).append(" SIP/2.0\r\n")
        }
        val bodyBytes = body.toByteArray(Charsets.UTF_8)
        var hasContentLength = false
        for ((key, value) in headers) {
            if (key.equals("Content-Length", ignoreCase = true)) {
                hasContentLength = true
            }
            sb.append(key).append(": ").append(value).append("\r\n")
        }
        if (!hasContentLength) {
            sb.append("Content-Length: ").append(bodyBytes.size).append("\r\n")
        }
        sb.append("\r\n")
        sb.append(body)
        return sb.toString()
    }

    companion object {
        /**
         * Parses a SIP request or response from wire format (CRLF or LF line endings).
         */
        fun parse(raw: String): SipMessage {
            val normalized = raw.replace("\r\n", "\n")
            val splitIdx = normalized.indexOf("\n\n")
            val headerPart = if (splitIdx >= 0) normalized.substring(0, splitIdx) else normalized
            val bodyPart = if (splitIdx >= 0) normalized.substring(splitIdx + 2) else ""

            val lines = headerPart.split('\n').filter { it.isNotEmpty() }
            require(lines.isNotEmpty()) { "Empty SIP message" }

            val startLine = lines.first().trim()
            val headers = LinkedHashMap<String, String>()
            for (i in 1 until lines.size) {
                val colon = lines[i].indexOf(':')
                require(colon > 0) { "Malformed SIP header line: ${lines[i]}" }
                val name = lines[i].substring(0, colon).trim()
                val value = lines[i].substring(colon + 1).trim()
                headers[name] = value
            }

            return if (startLine.startsWith("SIP/2.0 ")) {
                val parts = startLine.split(' ', limit = 3)
                require(parts.size >= 2) { "Malformed SIP status line: $startLine" }
                val code = parts[1].toIntOrNull()
                    ?: throw IllegalArgumentException("Invalid SIP status code: ${parts[1]}")
                val reason = if (parts.size == 3) parts[2] else ""
                SipMessage(
                    method = headers["CSeq"]?.substringAfter(' ')?.trim().orEmpty(),
                    requestUri = "",
                    headers = headers,
                    body = bodyPart,
                    statusCode = code,
                    reasonPhrase = reason
                )
            } else {
                val parts = startLine.split(' ', limit = 3)
                require(parts.size == 3 && parts[2].startsWith("SIP/")) {
                    "Malformed SIP request line: $startLine"
                }
                SipMessage(
                    method = parts[0].uppercase(),
                    requestUri = parts[1],
                    headers = headers,
                    body = bodyPart
                )
            }
        }
    }
}

class SipBridge(
    private val domain: String,
    private val localUser: String
) {
    fun generateSdpOffer(
        sessionIp: String,
        rtpPort: Int,
        codecs: List<AudioCodec> = listOf(AudioCodec.PCMU_8K, AudioCodec.OPUS_16K),
        sessionId: Long = 1L
    ): String {
        val payloadTypes = mutableListOf<Int>()
        val rtpmaps = mutableListOf<String>()
        for (codec in codecs) {
            when (codec) {
                AudioCodec.PCMU_8K -> {
                    payloadTypes.add(0)
                    rtpmaps.add("a=rtpmap:0 PCMU/8000")
                }
                AudioCodec.OPUS_16K -> {
                    payloadTypes.add(111)
                    rtpmaps.add("a=rtpmap:111 opus/48000/2")
                }
                AudioCodec.PCM16_16K -> {
                    // PCM16_16K is internal/local; skip in standard SIP SDP unless mapped.
                }
            }
        }
        require(payloadTypes.isNotEmpty()) { "No SIP-compatible codecs specified" }

        val sb = StringBuilder()
        sb.append("v=0\r\n")
        sb.append("o=- ").append(sessionId).append(' ').append(sessionId)
            .append(" IN IP4 ").append(sessionIp).append("\r\n")
        sb.append("s=OmniSIM\r\n")
        sb.append("c=IN IP4 ").append(sessionIp).append("\r\n")
        sb.append("t=0 0\r\n")
        sb.append("m=audio ").append(rtpPort).append(" RTP/AVP ")
            .append(payloadTypes.joinToString(" ")).append("\r\n")
        for (line in rtpmaps) {
            sb.append(line).append("\r\n")
        }
        sb.append("a=sendrecv\r\n")
        return sb.toString()
    }

    fun generateSdpAnswer(
        sessionIp: String,
        rtpPort: Int,
        selectedCodec: AudioCodec = AudioCodec.PCMU_8K,
        sessionId: Long = 1L
    ): String = generateSdpOffer(
        sessionIp = sessionIp,
        rtpPort = rtpPort,
        codecs = listOf(selectedCodec),
        sessionId = sessionId
    )

    fun toSip(envelope: Envelope): SipMessage? {
        val number = envelope.payload["number"] ?: envelope.payload["to"] ?: ""
        val uri = if (number.isNotEmpty()) "sip:$number@$domain" else "sip:$domain"
        val baseHeaders = mutableMapOf(
            "From" to "<sip:$localUser@$domain>",
            "To" to "<$uri>",
            "Call-ID" to (envelope.callId ?: envelope.id),
            "X-OmniSIM-Slot" to (envelope.simSlot ?: 0).toString(),
            "X-OmniSIM-Gen" to (envelope.generation ?: 0).toString()
        )
        return when (envelope.type) {
            "sip.register" -> {
                val expires = envelope.payload["expires"] ?: "3600"
                SipMessage("REGISTER", "sip:$domain", baseHeaders + ("Expires" to expires))
            }
            "call.dial" -> {
                val ip = envelope.payload["ip"]
                val rtpPort = envelope.payload["rtpPort"]?.toIntOrNull()
                val body = if (ip != null && rtpPort != null) {
                    generateSdpOffer(ip, rtpPort)
                } else {
                    ""
                }
                SipMessage("INVITE", uri, baseHeaders + ("Content-Type" to "application/sdp"), body)
            }
            "call.accept", "call.ok" -> {
                val ip = envelope.payload["ip"]
                val rtpPort = envelope.payload["rtpPort"]?.toIntOrNull()
                val body = if (ip != null && rtpPort != null) {
                    generateSdpAnswer(ip, rtpPort)
                } else {
                    ""
                }
                val headers = if (body.isNotEmpty()) {
                    baseHeaders + ("Content-Type" to "application/sdp")
                } else {
                    baseHeaders
                }
                SipMessage(
                    method = "INVITE",
                    requestUri = "",
                    headers = headers,
                    body = body,
                    statusCode = 200,
                    reasonPhrase = "OK"
                )
            }
            "call.hangup" -> SipMessage("BYE", uri, baseHeaders)
            "call.cancel" -> SipMessage("CANCEL", uri, baseHeaders)
            "call.dtmf" -> {
                val digit = envelope.payload["digit"] ?: return null
                SipMessage(
                    "INFO",
                    uri,
                    baseHeaders + ("Content-Type" to "application/dtmf-relay"),
                    "Signal=$digit\r\nDuration=160\r\n"
                )
            }
            "sms.send" -> SipMessage(
                "MESSAGE",
                uri,
                baseHeaders + ("Content-Type" to "text/plain; charset=utf-8"),
                envelope.payload["body"] ?: ""
            )
            else -> null
        }
    }

    fun fromSip(message: SipMessage, nowMs: Long = System.currentTimeMillis()): Envelope? {
        val callId = message.headers["Call-ID"] ?: return null
        val simSlot = message.headers["X-OmniSIM-Slot"]?.toIntOrNull() ?: 0
        val gen = message.headers["X-OmniSIM-Gen"]?.toIntOrNull() ?: 0
        val from = message.headers["From"] ?: ""

        if (message.statusCode != null) {
            return when (message.statusCode) {
                200 -> Envelope(
                    id = "sip-$nowMs",
                    type = "call.accepted",
                    ts = nowMs,
                    transport = TransportKind.SIP,
                    callId = callId,
                    generation = gen,
                    simSlot = simSlot,
                    payload = if (message.body.isNotEmpty()) mapOf("sdp" to message.body) else emptyMap()
                )
                else -> null
            }
        }

        return when (message.method.uppercase()) {
            "REGISTER" -> Envelope(
                id = "sip-$nowMs",
                type = "sip.register",
                ts = nowMs,
                transport = TransportKind.SIP,
                callId = callId,
                generation = gen,
                simSlot = simSlot,
                payload = mapOf(
                    "from" to from,
                    "expires" to (message.headers["Expires"] ?: "3600")
                )
            )
            "INVITE" -> Envelope(
                id = "sip-$nowMs",
                type = "call.incoming",
                ts = nowMs,
                transport = TransportKind.SIP,
                callId = callId,
                generation = gen,
                simSlot = simSlot,
                payload = if (message.body.isNotEmpty()) {
                    mapOf("from" to from, "sdp" to message.body)
                } else {
                    mapOf("from" to from)
                }
            )
            "BYE", "CANCEL" -> Envelope(
                id = "sip-$nowMs",
                type = "call.hangup",
                ts = nowMs,
                transport = TransportKind.SIP,
                callId = callId,
                generation = gen,
                simSlot = simSlot
            )
            "INFO" -> {
                val signal = Regex("Signal=([^\\r\\n]+)").find(message.body)?.groupValues?.get(1)?.trim()
                    ?: return null
                Envelope(
                    id = "sip-$nowMs",
                    type = "call.dtmf",
                    ts = nowMs,
                    transport = TransportKind.SIP,
                    callId = callId,
                    generation = gen,
                    simSlot = simSlot,
                    payload = mapOf("digit" to signal)
                )
            }
            "MESSAGE" -> Envelope(
                id = "sip-$nowMs",
                type = "sms.incoming",
                ts = nowMs,
                transport = TransportKind.SIP,
                callId = callId,
                simSlot = simSlot,
                payload = mapOf("from" to from, "body" to message.body)
            )
            else -> null
        }
    }
}

