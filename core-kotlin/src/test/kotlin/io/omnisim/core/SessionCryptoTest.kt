/*
 * OmniSIM Bridge Source-Available Noncommercial License
 *
 * Copyright (c) 2026 OmniSIM Bridge Contributors
 */
package io.omnisim.core

import kotlin.test.Test
import kotlin.test.assertContentEquals
import kotlin.test.assertEquals
import kotlin.test.assertFailsWith
import kotlin.test.assertFalse
import kotlin.test.assertTrue

class SessionCryptoTest {
    @Test
    fun ecdhDerivesMatchingSessionKeys() {
        val alice = SessionCrypto.generateKeyPair()
        val bob = SessionCrypto.generateKeyPair()

        val aliceDecodedBob = SessionCrypto.decodePublicKey(bob.public.encoded)
        val bobDecodedAlice = SessionCrypto.decodePublicKey(alice.public.encoded)

        val k1 = SessionCrypto.deriveSessionKey(alice, aliceDecodedBob)
        val k2 = SessionCrypto.deriveSessionKey(bob, bobDecodedAlice)

        assertEquals(32, k1.size)
        assertContentEquals(k1, k2)
    }

    @Test
    fun aesGcmRoundTripWithAad() {
        val alice = SessionCrypto.generateKeyPair()
        val bob = SessionCrypto.generateKeyPair()
        val key = SessionCrypto.deriveSessionKey(alice, bob.public)

        val tx = SessionCrypto.AesGcmChannel(key)
        val rx = SessionCrypto.AesGcmChannel(key)
        val plaintext = "hello omnisim".toByteArray()
        val aad = "call-1:gen-2".toByteArray()

        val encrypted = tx.encrypt(plaintext, aad)
        assertFalse(encrypted.contentEquals(plaintext))

        val decrypted = rx.decrypt(encrypted, aad)
        assertContentEquals(plaintext, decrypted)

        assertFailsWith<Exception> {
            rx.decrypt(encrypted, "wrong-aad".toByteArray())
        }
    }

    @Test
    fun fingerprintFormatIsSixHexPairs() {
        val kp = SessionCrypto.generateKeyPair()
        val fp = SessionCrypto.fingerprint(kp.public)
        val parts = fp.split(":")
        assertEquals(6, parts.size)
        assertTrue(parts.all { it.length == 2 && it.all { c -> c in '0'..'9' || c in 'A'..'F' } })
    }
}
