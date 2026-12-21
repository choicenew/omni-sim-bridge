package io.omnisim.core

enum class TransportKind(val wireName: String) {
    BLE("ble"),
    VOWLAN("vowlan"),
    RELAY("relay"),
    SIP("sip");

    companion object {
        fun fromWire(value: String): TransportKind =
            entries.firstOrNull { it.wireName == value }
                ?: throw IllegalArgumentException("Unknown transport: $value")
    }
}

enum class AudioCodec(val sampleRateHz: Int, val frameMs: Int) {
    OPUS_16K(16_000, 20),
    PCM16_16K(16_000, 20),
    PCMU_8K(8_000, 20)
}

data class Envelope(
    val v: Int = 1,
    val id: String,
    val type: String,
    val ts: Long,
    val transport: TransportKind,
    val callId: String? = null,
    val generation: Int? = null,
    val simSlot: Int? = null,
    val payload: Map<String, String> = emptyMap()
)

data class PinnedCall(
    val callId: String,
    val generation: Int,
    val transport: TransportKind,
    val simSlot: Int
)

/**
 * Ensures each call stays pinned to a single transport and generation
 * to prevent mid-call drift between BLE, VoWLAN, Relay, and SIP.
 */
class CallTransportRouter {
    private val activeCalls = mutableMapOf<String, PinnedCall>()

    fun pin(callId: String, generation: Int, transport: TransportKind, simSlot: Int = 0): PinnedCall {
        val existing = activeCalls[callId]
        if (existing != null) {
            require(existing.generation == generation && existing.transport == transport) {
                "Call $callId is already pinned to ${existing.transport} (gen=${existing.generation})"
            }
            return existing
        }
        return PinnedCall(callId, generation, transport, simSlot).also { activeCalls[callId] = it }
    }

    fun validate(envelope: Envelope): Boolean {
        val callId = envelope.callId ?: return true
        val pinned = activeCalls[callId] ?: return true
        val gen = envelope.generation ?: return false
        return pinned.transport == envelope.transport && pinned.generation == gen
    }

    fun release(callId: String): PinnedCall? = activeCalls.remove(callId)

    fun activeCount(): Int = activeCalls.size
}
