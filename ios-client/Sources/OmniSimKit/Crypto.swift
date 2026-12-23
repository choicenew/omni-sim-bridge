// OmniSIM Bridge Source-Available Noncommercial License — Copyright (c) 2026 choicenew. All rights reserved.

import Foundation
#if canImport(CryptoKit)
import CryptoKit

/// End-to-end encryption using P-256 ECDH + HKDF-SHA256 + AES-256-GCM.
///
/// Matches the wire format of `core-kotlin/Crypto.kt`:
/// - Session key: HKDF-SHA256 over the P-256 ECDH shared secret with a 32-byte zero salt,
///   info = `"omnisim-v1"`, output length = 32 bytes.
/// - Encrypted frame: `nonce (12 bytes) || ciphertext || tag (16 bytes)`.
/// - Nonce layout: `salt (4 bytes) || big-endian txCounter (8 bytes)`.
public enum SessionCrypto {
    public enum CryptoError: Error, Equatable {
        case frameTooShort
        case invalidKeySize
        case invalidNonceSize
    }

    public static func generateKeyPair() -> P256.KeyAgreement.PrivateKey {
        P256.KeyAgreement.PrivateKey()
    }

    public static func decodePublicKey(spkiBytes: Data) throws -> P256.KeyAgreement.PublicKey {
        try P256.KeyAgreement.PublicKey(derRepresentation: spkiBytes)
    }

    public static func deriveSessionKey(
        localPrivateKey: P256.KeyAgreement.PrivateKey,
        peerPublicKey: P256.KeyAgreement.PublicKey,
        info: Data = Data("omnisim-v1".utf8)
    ) throws -> SymmetricKey {
        let sharedSecret = try localPrivateKey.sharedSecretFromKeyAgreement(with: peerPublicKey)
        return sharedSecret.hkdfDerivedSymmetricKey(
            using: SHA256.self,
            salt: Data(repeating: 0, count: 32),
            sharedInfo: info,
            outputByteCount: 32
        )
    }

    public static func hkdfSha256(ikm: Data, salt: Data, info: Data, length: Int) -> Data {
        let symmetric = HKDF<SHA256>.deriveKey(
            inputKeyMaterial: SymmetricKey(data: ikm),
            salt: salt,
            info: info,
            outputByteCount: length
        )
        return symmetric.withUnsafeBytes { Data($0) }
    }

    /// Returns the first 6 bytes of SHA-256(SPKI DER) formatted as colon-separated uppercase hex.
    public static func fingerprint(publicKey: P256.KeyAgreement.PublicKey) -> String {
        let digest = SHA256.hash(data: publicKey.derRepresentation)
        return digest.prefix(6).map { String(format: "%02X", $0) }.joined(separator: ":")
    }

    /// AES-256-GCM framing channel with deterministic 12-byte nonce (4-byte salt + 8-byte BE counter).
    public final class AesGcmChannel {
        private let key: SymmetricKey
        private let salt: Data
        private let lock = NSLock()
        private var txCounter: UInt64 = 0

        public init(sessionKey: SymmetricKey, salt: Data? = nil) throws {
            let keyData = sessionKey.withUnsafeBytes { Data($0) }
            guard keyData.count == 32 else {
                throw CryptoError.invalidKeySize
            }
            let resolvedSalt: Data
            if let salt = salt {
                guard salt.count == 4 else {
                    throw CryptoError.invalidNonceSize
                }
                resolvedSalt = salt
            } else {
                var bytes = [UInt8](repeating: 0, count: 4)
                for i in bytes.indices {
                    bytes[i] = UInt8.random(in: 0...255)
                }
                resolvedSalt = Data(bytes)
            }
            self.key = sessionKey
            self.salt = resolvedSalt
        }

        public convenience init(sessionKeyBytes: Data, salt: Data? = nil) throws {
            try self.init(sessionKey: SymmetricKey(data: sessionKeyBytes), salt: salt)
        }

        public func encrypt(plaintext: Data, aad: Data = Data()) throws -> Data {
            let counter: UInt64 = lock.withLock {
                txCounter += 1
                return txCounter
            }
            var nonceBytes = Data(capacity: 12)
            nonceBytes.append(salt)
            var beCounter = counter.bigEndian
            withUnsafeBytes(of: &beCounter) { nonceBytes.append(contentsOf: $0) }

            let nonce = try AES.GCM.Nonce(data: nonceBytes)
            let sealed = try AES.GCM.seal(plaintext, using: key, nonce: nonce, authenticating: aad)

            var frame = Data(capacity: 12 + sealed.ciphertext.count + sealed.tag.count)
            frame.append(nonceBytes)
            frame.append(sealed.ciphertext)
            frame.append(sealed.tag)
            return frame
        }

        public func decrypt(frame: Data, aad: Data = Data()) throws -> Data {
            // Minimum frame size: 12-byte nonce + 16-byte GCM tag + >= 1 byte or empty payload
            guard frame.count >= 28 else {
                throw CryptoError.frameTooShort
            }
            let nonceBytes = frame.prefix(12)
            let ctAndTag = frame.dropFirst(12)
            let ct = ctAndTag.dropLast(16)
            let tag = ctAndTag.suffix(16)

            let nonce = try AES.GCM.Nonce(data: nonceBytes)
            let box = try AES.GCM.SealedBox(nonce: nonce, ciphertext: ct, tag: tag)
            return try AES.GCM.open(box, using: key, authenticating: aad)
        }
    }
}
#endif
