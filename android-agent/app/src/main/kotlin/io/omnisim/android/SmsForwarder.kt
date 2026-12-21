// SPDX-License-Identifier: MIT
// Copyright (c) 2026 OmniSIM Bridge Contributors

package io.omnisim.android

import io.omnisim.core.Envelope
import io.omnisim.core.TransportKind
import java.util.UUID
import java.util.concurrent.CopyOnWriteArrayList

/**
 * Normalized multi-SIM SMS record emitted by [SmsForwarder].
 */
data class SmsRecord(
    val id: String,
    val simSlot: Int,
    val sender: String,
    val body: String,
    val timestampMs: Long,
    val otpCode: String? = null,
    val source: String = "telephony"
)

/**
 * Observer notified when an SMS is synced or extracted from a notification fallback.
 */
fun interface SmsForwardListener {
    fun onSmsForwarded(record: SmsRecord, envelope: Envelope)
}

/**
 * Multi-SIM SMS sync, OTP code extraction, and MIUI/HyperOS notification-fallback helper.
 *
 * Some Xiaomi MIUI/HyperOS builds restrict background `SMS_RECEIVED` broadcasts for
 * third-party apps. [fromNotification] lets a `NotificationListenerService` feed the
 * same normalized pipeline when the broadcast path is blocked.
 */
class SmsForwarder(
    private val defaultTransport: () -> TransportKind = { TransportKind.VOWLAN },
    private val clockMs: () -> Long = { System.currentTimeMillis() }
) {
    private val listeners = CopyOnWriteArrayList<SmsForwardListener>()

    fun addListener(listener: SmsForwardListener) {
        listeners.addIfAbsent(listener)
    }

    fun removeListener(listener: SmsForwardListener) {
        listeners.remove(listener)
    }

    /**
     * Handles a standard multi-SIM SMS received via `Telephony.Sms.Intents`.
     */
    fun onSmsReceived(
        simSlot: Int,
        sender: String,
        body: String,
        timestampMs: Long = clockMs(),
        transport: TransportKind = defaultTransport()
    ): SmsRecord {
        require(simSlot in 0..1) { "simSlot must be 0 or 1, got $simSlot" }
        val record = SmsRecord(
            id = "sms-${UUID.randomUUID()}",
            simSlot = simSlot,
            sender = sender,
            body = body,
            timestampMs = timestampMs,
            otpCode = extractOtp(body),
            source = "telephony"
        )
        emit(record, transport)
        return record
    }

    /**
     * Fallback entry point for MIUI/HyperOS devices where `NotificationListenerService`
     * captures incoming SMS/OTP notifications when `SMS_RECEIVED` is suppressed.
     */
    fun fromNotification(
        packageName: String,
        title: String,
        text: String,
        simSlot: Int = 0,
        timestampMs: Long = clockMs(),
        transport: TransportKind = defaultTransport()
    ): SmsRecord? {
        if (!isKnownSmsPackage(packageName) || text.isBlank()) return null
        val record = SmsRecord(
            id = "sms-${UUID.randomUUID()}",
            simSlot = simSlot.coerceIn(0, 1),
            sender = title.ifBlank { packageName },
            body = text,
            timestampMs = timestampMs,
            otpCode = extractOtp(text),
            source = "notification:$packageName"
        )
        emit(record, transport)
        return record
    }

    private fun emit(record: SmsRecord, transport: TransportKind) {
        val payload = buildMap {
            put("from", record.sender)
            put("body", record.body)
            put("source", record.source)
            record.otpCode?.let { put("otp", it) }
        }
        val envelope = Envelope(
            id = "env-${UUID.randomUUID()}",
            type = "sms.incoming",
            ts = record.timestampMs,
            transport = transport,
            simSlot = record.simSlot,
            payload = payload
        )
        listeners.forEach { it.onSmsForwarded(record, envelope) }
    }

    companion object {
        private val OTP_KEYWORD_REGEX = Regex(
            pattern = """(?i)(?:code|otp|passcode|pin|verification|verify|token)[^\d]{0,16}(\d{4,8})\b"""
        )
        private val STANDALONE_OTP_REGEX = Regex("""\b(\d{6})\b""")

        private val KNOWN_SMS_PACKAGES = setOf(
            "com.android.mms",
            "com.google.android.apps.messaging",
            "com.samsung.android.messaging",
            "com.miui.mms"
        )

        /**
         * Extracts a 4–8 digit OTP code using keyword proximity first, then falls back
         * to a standalone 6-digit code.
         */
        fun extractOtp(body: String): String? {
            OTP_KEYWORD_REGEX.find(body)?.groupValues?.getOrNull(1)?.let { return it }
            return STANDALONE_OTP_REGEX.find(body)?.groupValues?.getOrNull(1)
        }

        fun isKnownSmsPackage(packageName: String): Boolean =
            packageName in KNOWN_SMS_PACKAGES
    }
}
