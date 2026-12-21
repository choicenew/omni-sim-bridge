package io.omnisim.core

import java.nio.ByteBuffer
import java.security.KeyFactory
import java.security.KeyPair
import java.security.KeyPairGenerator
import java.security.MessageDigest
import java.security.PublicKey
import java.security.SecureRandom
import java.security.spec.ECGenParameterSpec
import java.security.spec.X509EncodedKeySpec
import java.util.concurrent.atomic.AtomicLong
import javax.crypto.Cipher
import javax.crypto.KeyAgreement
import javax.crypto.Mac
import javax.crypto.spec.GCMParameterSpec
import javax.crypto.spec.SecretKeySpec

/**
 * End-to-end encryption using P-256 ECDH + HKDF-SHA256 + AES-256-GCM.
 */
object SessionCrypto {
    private const val GCM_TAG_BITS = 128

    fun generateKeyPair(): KeyPair {
        val gen = KeyPairGenerator.getInstance("EC")
        gen.initialize(ECGenParameterSpec("secp256r1"))
        return gen.generateKeyPair()
    }

    fun decodePublicKey(spkiBytes: ByteArray): PublicKey =
        KeyFactory.getInstance("EC").generatePublic(X509EncodedKeySpec(spkiBytes))

    fun deriveSessionKey(localKeyPair: KeyPair, peerPublicKey: PublicKey, info: ByteArray = "omnisim-v1".toByteArray()): ByteArray {
        val agreement = KeyAgreement.getInstance("ECDH")
        agreement.init(localKeyPair.private)
        agreement.doPhase(peerPublicKey, true)
        val sharedSecret = agreement.generateSecret()
        return hkdfSha256(sharedSecret, salt = ByteArray(32), info = info, length = 32)
    }

    fun hkdfSha256(ikm: ByteArray, salt: ByteArray, info: ByteArray, length: Int): ByteArray {
        val mac = Mac.getInstance("HmacSHA256")
        mac.init(SecretKeySpec(salt, "HmacSHA256"))
        val prk = mac.doFinal(ikm)
        mac.init(SecretKeySpec(prk, "HmacSHA256"))
        val out = ByteArray(length)
        var t = ByteArray(0)
        var offset = 0
        var counter: Byte = 1
        while (offset < length) {
            mac.reset()
            mac.update(t)
            mac.update(info)
            mac.update(counter++)
            t = mac.doFinal()
            val copy = minOf(t.size, length - offset)
            System.arraycopy(t, 0, out, offset, copy)
            offset += copy
        }
        return out
    }

    fun fingerprint(publicKey: PublicKey): String {
        val hash = MessageDigest.getInstance("SHA-256").digest(publicKey.encoded)
        return hash.take(6).joinToString(":") { "%02X".format(it) }
    }

    class AesGcmChannel(sessionKey: ByteArray, private val salt: ByteArray = ByteArray(4).also { SecureRandom().nextBytes(it) }) {
        private val keySpec = SecretKeySpec(sessionKey, "AES")
        private val txCounter = AtomicLong(0)

        fun encrypt(plaintext: ByteArray, aad: ByteArray = ByteArray(0)): ByteArray {
            val nonce = ByteBuffer.allocate(12)
                .put(salt)
                .putLong(txCounter.incrementAndGet())
                .array()
            val cipher = Cipher.getInstance("AES/GCM/NoPadding")
            cipher.init(Cipher.ENCRYPT_MODE, keySpec, GCMParameterSpec(GCM_TAG_BITS, nonce))
            if (aad.isNotEmpty()) cipher.updateAAD(aad)
            val ct = cipher.doFinal(plaintext)
            return nonce + ct
        }

        fun decrypt(frame: ByteArray, aad: ByteArray = ByteArray(0)): ByteArray {
            require(frame.size > 12) { "Encrypted frame too short" }
            val nonce = frame.copyOfRange(0, 12)
            val ct = frame.copyOfRange(12, frame.size)
            val cipher = Cipher.getInstance("AES/GCM/NoPadding")
            cipher.init(Cipher.DECRYPT_MODE, keySpec, GCMParameterSpec(GCM_TAG_BITS, nonce))
            if (aad.isNotEmpty()) cipher.updateAAD(aad)
            return cipher.doFinal(ct)
        }
    }
}
