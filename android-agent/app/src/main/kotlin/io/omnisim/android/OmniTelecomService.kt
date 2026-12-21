// SPDX-License-Identifier: MIT
// Copyright (c) 2026 OmniSIM Bridge Contributors

package io.omnisim.android

import io.omnisim.core.CallTransportRouter
import io.omnisim.core.Envelope
import io.omnisim.core.PinnedCall
import io.omnisim.core.TransportKind
import java.util.UUID
import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.CopyOnWriteArrayList
import java.util.concurrent.atomic.AtomicInteger

/**
 * Lifecycle phase of a dual-SIM GSM/VoLTE call managed by [OmniTelecomService].
 */
enum class CallPhase {
    RINGING_INCOMING,
    DIALING_OUTGOING,
    ACTIVE,
    HELD,
    DISCONNECTED
}

/**
 * Snapshot of a call currently tracked by the Android SIM holder.
 */
data class ManagedCall(
    val callId: String,
    val generation: Int,
    val simSlot: Int,
    val peerNumber: String,
    val phase: CallPhase,
    val transport: TransportKind,
    val muted: Boolean = false,
    val earpieceSilenced: Boolean = false,
    val startedAtMs: Long = System.currentTimeMillis()
)

/**
 * Observer notified on call state transitions and emitted control envelopes.
 */
interface OmniTelecomListener {
    fun onCallStateChanged(call: ManagedCall)
    fun onControlEnvelope(envelope: Envelope)
}

/**
 * Dual-SIM call state manager aligned with [CallTransportRouter].
 *
 * Each call is assigned a monotonically increasing generation and pinned to a single
 * [TransportKind] (BLE, VoWLAN, Relay, or SIP) for its entire lifetime to prevent
 * mid-call audio/signaling drift. Intended to be backed by an Android
 * `InCallService` / default-dialer role alongside `gsm2sip-client-android` (Madoka).
 */
class OmniTelecomService(
    private val router: CallTransportRouter = CallTransportRouter(),
    private val preferredTransport: () -> TransportKind = { TransportKind.VOWLAN },
    private val clockMs: () -> Long = { System.currentTimeMillis() }
) {
    private val generationSeq = AtomicInteger(1)
    private val calls = ConcurrentHashMap<String, ManagedCall>()
    private val listeners = CopyOnWriteArrayList<OmniTelecomListener>()

    fun addListener(listener: OmniTelecomListener) {
        listeners.addIfAbsent(listener)
    }

    fun removeListener(listener: OmniTelecomListener) {
        listeners.remove(listener)
    }

    fun activeCalls(): List<ManagedCall> = calls.values.toList()

    fun getCall(callId: String): ManagedCall? = calls[callId]

    /**
     * Registers an incoming GSM/VoLTE call on [simSlot] (0 or 1) and pins it to [transport].
     */
    fun onIncomingCall(
        callId: String = newCallId(),
        simSlot: Int,
        fromNumber: String,
        transport: TransportKind = preferredTransport()
    ): ManagedCall {
        require(simSlot in 0..1) { "simSlot must be 0 or 1, got $simSlot" }
        val gen = generationSeq.getAndIncrement()
        val pinned: PinnedCall = router.pin(callId, gen, transport, simSlot)
        val call = ManagedCall(
            callId = pinned.callId,
            generation = pinned.generation,
            simSlot = pinned.simSlot,
            peerNumber = fromNumber,
            phase = CallPhase.RINGING_INCOMING,
            transport = pinned.transport,
            startedAtMs = clockMs()
        )
        calls[callId] = call
        emitState(call)
        emitEnvelope(
            Envelope(
                id = newEnvelopeId(),
                type = "call.incoming",
                ts = clockMs(),
                transport = pinned.transport,
                callId = call.callId,
                generation = call.generation,
                simSlot = call.simSlot,
                payload = mapOf("from" to fromNumber)
            )
        )
        return call
    }

    /**
     * Initiates an outgoing call on [simSlot] and pins it to [transport].
     */
    fun placeOutgoingCall(
        toNumber: String,
        simSlot: Int = 0,
        callId: String = newCallId(),
        transport: TransportKind = preferredTransport()
    ): ManagedCall {
        require(simSlot in 0..1) { "simSlot must be 0 or 1, got $simSlot" }
        val gen = generationSeq.getAndIncrement()
        val pinned: PinnedCall = router.pin(callId, gen, transport, simSlot)
        val call = ManagedCall(
            callId = pinned.callId,
            generation = pinned.generation,
            simSlot = pinned.simSlot,
            peerNumber = toNumber,
            phase = CallPhase.DIALING_OUTGOING,
            transport = pinned.transport,
            startedAtMs = clockMs()
        )
        calls[callId] = call
        emitState(call)
        emitEnvelope(
            Envelope(
                id = newEnvelopeId(),
                type = "call.dial",
                ts = clockMs(),
                transport = pinned.transport,
                callId = call.callId,
                generation = call.generation,
                simSlot = call.simSlot,
                payload = mapOf("number" to toNumber)
            )
        )
        return call
    }

    /**
     * Validates an inbound control envelope against the call's pinned transport and generation,
     * rejecting mid-call drift.
     */
    fun acceptInboundEnvelope(envelope: Envelope): Boolean {
        if (!router.validate(envelope)) {
            return false
        }
        val callId = envelope.callId ?: return true
        return when (envelope.type) {
            "call.answer" -> transition(callId, CallPhase.ACTIVE) != null
            "call.hold" -> transition(callId, CallPhase.HELD) != null
            "call.hangup", "call.reject" -> hangup(callId, emitRemote = false) != null
            "call.dtmf" -> {
                val digit = envelope.payload["digit"] ?: return false
                sendDtmf(callId, digit)
            }
            else -> true
        }
    }

    fun answer(callId: String): ManagedCall? = transition(callId, CallPhase.ACTIVE)

    fun setHeld(callId: String, held: Boolean): ManagedCall? =
        transition(callId, if (held) CallPhase.HELD else CallPhase.ACTIVE)

    fun sendDtmf(callId: String, digit: String): Boolean {
        val call = calls[callId] ?: return false
        if (call.phase != CallPhase.ACTIVE || digit.length != 1) return false
        emitEnvelope(
            Envelope(
                id = newEnvelopeId(),
                type = "call.dtmf",
                ts = clockMs(),
                transport = call.transport,
                callId = call.callId,
                generation = call.generation,
                simSlot = call.simSlot,
                payload = mapOf("digit" to digit)
            )
        )
        return true
    }

    fun hangup(callId: String, emitRemote: Boolean = true): ManagedCall? {
        val existing = calls.remove(callId) ?: return null
        router.release(callId)
        val ended = existing.copy(phase = CallPhase.DISCONNECTED)
        emitState(ended)
        if (emitRemote) {
            emitEnvelope(
                Envelope(
                    id = newEnvelopeId(),
                    type = "call.hangup",
                    ts = clockMs(),
                    transport = ended.transport,
                    callId = ended.callId,
                    generation = ended.generation,
                    simSlot = ended.simSlot
                )
            )
        }
        return ended
    }

    private fun transition(callId: String, nextPhase: CallPhase): ManagedCall? {
        val existing = calls[callId] ?: return null
        val updated = existing.copy(phase = nextPhase)
        calls[callId] = updated
        emitState(updated)
        return updated
    }

    private fun emitState(call: ManagedCall) {
        listeners.forEach { it.onCallStateChanged(call) }
    }

    private fun emitEnvelope(envelope: Envelope) {
        listeners.forEach { it.onControlEnvelope(envelope) }
    }

    private fun newCallId(): String = "call-${UUID.randomUUID()}"
    private fun newEnvelopeId(): String = "env-${UUID.randomUUID()}"
}
