package io.omnisim.core

/**
 * Maps OmniSIM unified control envelopes to standard SIP requests and vice versa.
 */
data class SipMessage(
    val method: String,
    val requestUri: String,
    val headers: Map<String, String>,
    val body: String = ""
)

class SipBridge(
    private val domain: String,
    private val localUser: String
) {
    fun toSip(envelope: Envelope): SipMessage? {
        val number = envelope.payload["number"] ?: envelope.payload["to"] ?: ""
        val uri = "sip:$number@$domain"
        val baseHeaders = mutableMapOf(
            "From" to "<sip:$localUser@$domain>",
            "To" to "<$uri>",
            "Call-ID" to (envelope.callId ?: envelope.id),
            "X-OmniSIM-Slot" to (envelope.simSlot ?: 0).toString(),
            "X-OmniSIM-Gen" to (envelope.generation ?: 0).toString()
        )
        return when (envelope.type) {
            "call.dial" -> SipMessage("INVITE", uri, baseHeaders + ("Content-Type" to "application/sdp"))
            "call.hangup" -> SipMessage("BYE", uri, baseHeaders)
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
        return when (message.method.uppercase()) {
            "INVITE" -> Envelope(
                id = "sip-$nowMs",
                type = "call.incoming",
                ts = nowMs,
                transport = TransportKind.SIP,
                callId = callId,
                generation = gen,
                simSlot = simSlot,
                payload = mapOf("from" to from)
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
