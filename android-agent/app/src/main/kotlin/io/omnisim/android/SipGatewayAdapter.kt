// SPDX-License-Identifier: MIT
// Copyright (c) 2026 OmniSIM Bridge Contributors

package io.omnisim.android

import io.omnisim.core.Envelope
import io.omnisim.core.SipBridge
import io.omnisim.core.SipMessage
import io.omnisim.core.TransportKind

/**
 * Sink that transmits mapped [SipMessage] instances to a SIP stack
 * (e.g., `gsm2sip-client-android` / Madoka or an Asterisk/FreeSWITCH PBX).
 */
fun interface SipMessageSink {
    fun sendSipMessage(message: SipMessage)
}

/**
 * Bridges [OmniTelecomService] and [SmsForwarder] events into `io.omnisim.core.SipBridge`
 * and routes inbound SIP requests back into the Android SIM holder.
 */
class SipGatewayAdapter(
    private val sipBridge: SipBridge,
    private val telecomService: OmniTelecomService,
    private val smsForwarder: SmsForwarder,
    private val sink: SipMessageSink
) : OmniTelecomListener, SmsForwardListener {

    /**
     * Attaches this adapter as a listener to both [telecomService] and [smsForwarder].
     */
    fun start() {
        telecomService.addListener(this)
        smsForwarder.addListener(this)
    }

    /**
     * Detaches this adapter from [telecomService] and [smsForwarder].
     */
    fun stop() {
        telecomService.removeListener(this)
        smsForwarder.removeListener(this)
    }

    override fun onCallStateChanged(call: ManagedCall) {
        // State snapshots are tracked in OmniTelecomService; SIP messages are emitted from envelopes.
    }

    override fun onControlEnvelope(envelope: Envelope) {
        val sipMessage = sipBridge.toSip(envelope) ?: return
        sink.sendSipMessage(sipMessage)
    }

    override fun onSmsForwarded(record: SmsRecord, envelope: Envelope) {
        val sipMessage = sipBridge.toSip(envelope) ?: return
        sink.sendSipMessage(sipMessage)
    }

    /**
     * Converts an inbound [SipMessage] into an OmniSIM [Envelope] and dispatches it
     * to [telecomService] while enforcing transport/generation pinning.
     *
     * Returns `true` if the message was accepted and routed.
     */
    fun onInboundSip(message: SipMessage, nowMs: Long = System.currentTimeMillis()): Boolean {
        val envelope = sipBridge.fromSip(message, nowMs) ?: return false
        return when (envelope.type) {
            "call.incoming" -> {
                val from = envelope.payload["from"] ?: return false
                val simSlot = envelope.simSlot ?: 0
                telecomService.onIncomingCall(
                    callId = envelope.callId ?: envelope.id,
                    simSlot = simSlot,
                    fromNumber = from,
                    transport = TransportKind.SIP
                )
                true
            }
            "call.hangup" -> telecomService.acceptInboundEnvelope(envelope)
            "sms.incoming" -> {
                val from = envelope.payload["from"] ?: return false
                val body = envelope.payload["body"] ?: ""
                smsForwarder.onSmsReceived(
                    simSlot = envelope.simSlot ?: 0,
                    sender = from,
                    body = body,
                    timestampMs = nowMs,
                    transport = TransportKind.SIP
                )
                true
            }
            else -> telecomService.acceptInboundEnvelope(envelope)
        }
    }
}
