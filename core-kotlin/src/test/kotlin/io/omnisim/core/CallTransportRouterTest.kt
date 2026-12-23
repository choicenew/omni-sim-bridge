/*
 * OmniSIM Bridge Source-Available Noncommercial License
 *
 * Copyright (c) 2026 OmniSIM Bridge Contributors
 */
package io.omnisim.core

import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFailsWith
import kotlin.test.assertFalse
import kotlin.test.assertNotNull
import kotlin.test.assertNull
import kotlin.test.assertTrue

class CallTransportRouterTest {
    @Test
    fun pinsCallAndValidatesMatchingEnvelope() {
        val router = CallTransportRouter()
        val pinned = router.pin("c1", generation = 1, transport = TransportKind.BLE, simSlot = 0)
        assertEquals(1, router.activeCount())
        assertEquals(TransportKind.BLE, pinned.transport)

        val validEnv = Envelope(
            id = "e1",
            type = "call.dtmf",
            ts = 100L,
            transport = TransportKind.BLE,
            callId = "c1",
            generation = 1
        )
        assertTrue(router.validate(validEnv))

        val wrongTransport = validEnv.copy(transport = TransportKind.VOWLAN)
        assertFalse(router.validate(wrongTransport))

        val wrongGen = validEnv.copy(generation = 2)
        assertFalse(router.validate(wrongGen))

        val missingGen = validEnv.copy(generation = null)
        assertFalse(router.validate(missingGen))
    }

    @Test
    fun rejectsConflictingPinAndAllowsRelease() {
        val router = CallTransportRouter()
        router.pin("c2", generation = 1, transport = TransportKind.SIP)

        // Idempotent re-pin with same generation and transport
        router.pin("c2", generation = 1, transport = TransportKind.SIP)

        assertFailsWith<IllegalArgumentException> {
            router.pin("c2", generation = 1, transport = TransportKind.RELAY)
        }
        assertFailsWith<IllegalArgumentException> {
            router.pin("c2", generation = 2, transport = TransportKind.SIP)
        }

        val released = router.release("c2")
        assertNotNull(released)
        assertEquals(0, router.activeCount())
        assertNull(router.release("c2"))
    }
}
