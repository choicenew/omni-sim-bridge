package io.omnisim.core

/**
 * Pluggable transport interface shared by BLE, VoWLAN/Tailscale, Cloudflare Relay, and SIP.
 */
interface OmniTransport {
    val kind: TransportKind
    val isConnected: Boolean
    fun send(envelope: Envelope)
    fun sendAudio(callId: String, codec: AudioCodec, frame: ByteArray)
    fun close()
}

/**
 * Exponential backoff helper used by BLE and Relay reconnection loops (1s..16s).
 */
object ReconnectBackoff {
    private val stepsMs = longArrayOf(1_000, 2_000, 4_000, 8_000, 16_000)

    fun delayMs(attempt: Int): Long {
        if (attempt <= 0) return stepsMs.first()
        return stepsMs[minOf(attempt, stepsMs.lastIndex)]
    }
}

/**
 * Audio bridge contract implemented on Android by a Shizuku UserService
 * using TYPE_TELEPHONY capture/injection.
 */
interface CallAudioBridge {
    val supportedCodecs: Set<AudioCodec>
    fun start(callId: String, codec: AudioCodec): Boolean
    fun stop(callId: String)
    fun writeUplink(callId: String, frame: ByteArray)
    fun setLocalMicMuted(muted: Boolean)
    fun setLocalEarpieceSilenced(silenced: Boolean)
}
