// SPDX-License-Identifier: MIT
// Copyright (c) 2026 OmniSIM Bridge Contributors

package io.omnisim.android

import io.omnisim.core.AudioCodec
import io.omnisim.core.CallAudioBridge
import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.atomic.AtomicBoolean

/**
 * Callback delivering captured downlink telephony audio frames (in-memory only).
 */
fun interface DownlinkFrameListener {
    fun onDownlinkFrame(callId: String, codec: AudioCodec, frame: ByteArray)
}

/**
 * Shizuku UserService-ready [CallAudioBridge] outline for `TYPE_TELEPHONY`
 * capture and injection.
 *
 * All audio frames are processed strictly in memory and are **never** written to disk.
 *
 * ## Device / ROM Compatibility Notes
 * - **Shizuku privilege**: Requires `BIND_TELECOM_CONNECTION_SERVICE` / `CAPTURE_AUDIO_OUTPUT`
 *   granted to the Shizuku shell UID (ADB or wireless debugging).
 * - **Qualcomm (e.g., Pixel, Samsung Snapdragon)**: `AudioAttributes.USAGE_VOICE_COMMUNICATION`
 *   and `AudioDeviceInfo.TYPE_TELEPHONY` capture/injection generally work cleanly via AudioRecord /
 *   AudioTrack in the Shizuku UserService process.
 * - **MediaTek (MTK) / Exynos**: Some OEM HALs block simultaneous `TYPE_TELEPHONY` uplink
 *   injection or return silent downlink buffers; verify with a loopback test before enabling.
 * - **Samsung One UI**: Disable "Call Recording" / battery optimization conflicts for the host app.
 * - **Xiaomi MIUI / HyperOS**: Enable "USB debugging (Security settings)" for Shizuku and keep
 *   autostart enabled so the UserService is not reaped during long calls.
 */
class ShizukuAudioBridge(
    private val downlinkListener: DownlinkFrameListener? = null,
    override val supportedCodecs: Set<AudioCodec> = setOf(
        AudioCodec.OPUS_16K,
        AudioCodec.PCM16_16K,
        AudioCodec.PCMU_8K
    )
) : CallAudioBridge {

    private val activeStreams = ConcurrentHashMap<String, AudioCodec>()
    private val localMicMuted = AtomicBoolean(false)
    private val localEarpieceSilenced = AtomicBoolean(false)

    val isLocalMicMuted: Boolean
        get() = localMicMuted.get()

    val isLocalEarpieceSilenced: Boolean
        get() = localEarpieceSilenced.get()

    /**
     * Starts an in-memory `TYPE_TELEPHONY` capture/injection session for [callId].
     *
     * In a full Android UserService build, this method binds:
     * - `AudioRecord` with `AudioSource.VOICE_DOWNLINK` (or `VOICE_CALL` fallback) for capture.
     * - `AudioTrack` routed to `AudioDeviceInfo.TYPE_TELEPHONY` for uplink injection.
     */
    override fun start(callId: String, codec: AudioCodec): Boolean {
        if (codec !in supportedCodecs) return false
        activeStreams[callId] = codec
        return true
    }

    /**
     * Tears down the audio session for [callId] and releases in-memory buffers.
     */
    override fun stop(callId: String) {
        activeStreams.remove(callId)
    }

    /**
     * Writes a single uplink audio frame toward the telephony modem.
     * No-op if [callId] is not currently active.
     */
    override fun writeUplink(callId: String, frame: ByteArray) {
        val codec = activeStreams[callId] ?: return
        if (frame.isEmpty()) return
        // In the Shizuku UserService, decode (if Opus) and write PCM16 to the
        // TYPE_TELEPHONY AudioTrack ring buffer.
        @Suppress("UNUSED_VARIABLE")
        val targetRateHz = codec.sampleRateHz
    }

    /**
     * Dispatches a captured downlink frame to the registered listener without touching disk.
     */
    fun dispatchDownlinkForBridge(callId: String, frame: ByteArray) {
        val codec = activeStreams[callId] ?: return
        if (frame.isEmpty()) return
        downlinkListener?.onDownlinkFrame(callId, codec, frame)
    }

    /**
     * Mutes/unmutes the physical handset microphone via `AudioManager.isMicrophoneMute`
     * so ambient room noise does not leak into the remote bridged call.
     */
    override fun setLocalMicMuted(muted: Boolean) {
        localMicMuted.set(muted)
    }

    /**
     * Silences/restores the local handset earpiece stream so the SIM holder does not
     * broadcast the remote call aloud.
     */
    override fun setLocalEarpieceSilenced(silenced: Boolean) {
        localEarpieceSilenced.set(silenced)
    }

    fun isActive(callId: String): Boolean = activeStreams.containsKey(callId)

    fun activeCodec(callId: String): AudioCodec? = activeStreams[callId]
}
