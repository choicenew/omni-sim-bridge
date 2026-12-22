// SPDX-License-Identifier: MIT
// Copyright (c) 2026 OmniSIM Bridge Contributors

package io.omnisim.bridge

/**
 * Capability flags returned by `getCapabilities` on `MethodChannel("io.omnisim/bridge")`.
 */
data class OmniSimCapabilities(
    val supportsNativeCallKit: Boolean = false,
    val supportsShizukuAudio: Boolean = true,
    val supportsBle: Boolean = true,
    val supportsVoWlan: Boolean = true,
    val supportsRelay: Boolean = true,
    val supportsSip: Boolean = true
) {
    fun toMap(): Map<String, Boolean> = mapOf(
        "supportsNativeCallKit" to supportsNativeCallKit,
        "supportsShizukuAudio" to supportsShizukuAudio,
        "supportsBle" to supportsBle,
        "supportsVoWlan" to supportsVoWlan,
        "supportsRelay" to supportsRelay,
        "supportsSip" to supportsSip
    )
}

/**
 * Host contract backed by Tether's real `android/core` and `android/helper` Shizuku
 * audio bridge modules. Keeping this as an interface ensures the Flutter adapter stays
 * decoupled from `android/app` and does not affect `:app:assembleDebug`.
 */
interface OmniSimAndroidHost {
    fun dial(number: String, simSlot: Int, transport: String): Boolean
    fun answer(callId: String): Boolean
    fun hangup(callId: String): Boolean
    fun setMuted(callId: String, muted: Boolean): Boolean
    fun sendDtmf(callId: String, digit: String): Boolean
    fun sendSms(to: String, body: String, simSlot: Int): Boolean
    fun setTransport(transport: String): Boolean
    fun capabilities(): OmniSimCapabilities = OmniSimCapabilities()
}

/**
 * Result wrapper compatible with Flutter's `MethodChannel.Result` without requiring
 * a direct compile-time dependency on `io.flutter.plugin.common.MethodChannel`.
 */
interface OmniSimMethodResult {
    fun success(value: Any?)
    fun error(code: String, message: String?, details: Any? = null)
    fun notImplemented()
}

/**
 * Thin Kotlin handler implementing the `io.omnisim/bridge` MethodChannel contract:
 * - `dial(number, simSlot, transport)`
 * - `answer(callId)`
 * - `hangup(callId)`
 * - `setMuted(callId, muted)`
 * - `sendDtmf(callId, digit)`
 * - `sendSms(to, body, simSlot)`
 * - `setTransport(transport)`
 * - `getCapabilities()`
 */
class OmniSimMethodChannel(
    private val host: OmniSimAndroidHost
) {
    companion object {
        const val CHANNEL_NAME = "io.omnisim/bridge"
    }

    fun handle(method: String, arguments: Map<String, Any?>?, result: OmniSimMethodResult) {
        val args = arguments.orEmpty()
        try {
            when (method) {
                "dial" -> {
                    val number = args["number"] as? String
                        ?: return result.error("INVALID_ARGS", "Missing 'number'")
                    val simSlot = (args["simSlot"] as? Number)?.toInt() ?: 0
                    val transport = args["transport"] as? String ?: "vowlan"
                    result.success(host.dial(number, simSlot, transport))
                }
                "answer" -> {
                    val callId = args["callId"] as? String
                        ?: return result.error("INVALID_ARGS", "Missing 'callId'")
                    result.success(host.answer(callId))
                }
                "hangup" -> {
                    val callId = args["callId"] as? String
                        ?: return result.error("INVALID_ARGS", "Missing 'callId'")
                    result.success(host.hangup(callId))
                }
                "setMuted" -> {
                    val callId = args["callId"] as? String
                        ?: return result.error("INVALID_ARGS", "Missing 'callId'")
                    val muted = args["muted"] as? Boolean ?: false
                    result.success(host.setMuted(callId, muted))
                }
                "sendDtmf" -> {
                    val callId = args["callId"] as? String
                        ?: return result.error("INVALID_ARGS", "Missing 'callId'")
                    val digit = args["digit"] as? String
                        ?: return result.error("INVALID_ARGS", "Missing 'digit'")
                    result.success(host.sendDtmf(callId, digit))
                }
                "sendSms" -> {
                    val to = args["to"] as? String
                        ?: return result.error("INVALID_ARGS", "Missing 'to'")
                    val body = args["body"] as? String ?: ""
                    val simSlot = (args["simSlot"] as? Number)?.toInt() ?: 0
                    result.success(host.sendSms(to, body, simSlot))
                }
                "setTransport" -> {
                    val transport = args["transport"] as? String
                        ?: return result.error("INVALID_ARGS", "Missing 'transport'")
                    result.success(host.setTransport(transport))
                }
                "getCapabilities" -> {
                    result.success(host.capabilities().toMap())
                }
                else -> result.notImplemented()
            }
        } catch (t: Throwable) {
            result.error("BRIDGE_ERROR", t.message ?: t::class.simpleName)
        }
    }
}
