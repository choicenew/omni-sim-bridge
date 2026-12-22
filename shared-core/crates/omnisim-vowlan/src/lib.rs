//! Zero-dependency VoWLAN transport framing, pure-Rust SHA-256/HMAC-SHA256
//! authentication, and manual endpoint configuration for OmniSIM Bridge.

pub mod endpoint;
pub mod framing;
pub mod hmac;
pub mod wifi_sync;

pub use endpoint::{
    validate_pairing_code, ConfigError, EndpointMode, VoWlanEndpointConfig, PAIRING_CODE_LEN,
};
pub use framing::{
    encode_authenticated_frame, encode_authenticated_frame_with_limit, encode_frame,
    encode_frame_with_limit, DecodedFrame, FrameDecoder, FrameError, DEFAULT_MAX_PAYLOAD_LEN,
    FLAG_HMAC_PRESENT, FRAME_MAGIC, FRAME_VERSION, HEADER_LEN, HMAC_TAG_LEN,
};
pub use hmac::{constant_time_eq, hmac_sha256, sha256, to_hex, verify_hmac_sha256, Sha256};
pub use wifi_sync::{
    validate_ssid, validate_wifi_password, HotspotBand, HotspotConfig, WifiCredential,
    WifiSecurity, WifiSyncError,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha256_fips_vectors() {
        assert_eq!(
            to_hex(&sha256(b"")),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            to_hex(&sha256(b"abc")),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            to_hex(&sha256(
                b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"
            )),
            "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
        );
    }

    #[test]
    fn hmac_sha256_rfc4231_vectors() {
        // Test case 2: key = "Jefe", data = "what do ya want for nothing?"
        let mac = hmac_sha256(b"Jefe", b"what do ya want for nothing?");
        assert_eq!(
            to_hex(&mac),
            "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843"
        );
        assert!(verify_hmac_sha256(
            b"Jefe",
            b"what do ya want for nothing?",
            &mac
        ));

        // Long key (> 64 bytes) — Test case 6
        let long_key = [0xaa_u8; 131];
        let data = b"Test Using Larger Than Block-Size Key - Hash Key First";
        assert_eq!(
            to_hex(&hmac_sha256(&long_key, data)),
            "60e431591ee0b67f0d8a26aacbf5b77f8e0bc6213728c5140546040f0ee37f54"
        );
    }

    #[test]
    fn framing_round_trip_and_coalescing() {
        let f1 = encode_frame(b"hello").unwrap();
        let f2 = encode_frame(b"").unwrap();
        let f3 = encode_frame(b"world!").unwrap();

        let mut decoder = FrameDecoder::new();
        decoder.push(&f1);
        decoder.push(&f2);
        decoder.push(&f3);

        assert_eq!(decoder.decode_next().unwrap().unwrap().payload, b"hello");
        assert_eq!(decoder.decode_next().unwrap().unwrap().payload, b"");
        assert_eq!(decoder.decode_next().unwrap().unwrap().payload, b"world!");
        assert_eq!(decoder.decode_next().unwrap(), None);
        assert_eq!(decoder.buffered_len(), 0);
    }

    #[test]
    fn framing_handles_partial_reads_and_truncation() {
        let key = b"pairing-session-key";
        let frame = encode_authenticated_frame(b"audio-pcm-frame-20ms", key).unwrap();

        let mut decoder = FrameDecoder::new();
        // Feed 1 byte at a time to simulate extreme TCP fragmentation.
        for (i, &byte) in frame.iter().enumerate() {
            decoder.push(&[byte]);
            if i + 1 < frame.len() {
                assert!(decoder.decode_next_verified(key).unwrap().is_none());
            } else {
                let payload = decoder.decode_next_verified(key).unwrap().unwrap();
                assert_eq!(payload, b"audio-pcm-frame-20ms");
            }
        }
    }

    #[test]
    fn framing_rejects_tampered_hmac_and_wrong_key() {
        let key = b"secret-key-123";
        let mut frame = encode_authenticated_frame(b"sms-forward-payload", key).unwrap();

        // Wrong key rejection
        let mut dec = FrameDecoder::new();
        dec.push(&frame);
        assert_eq!(
            dec.decode_next_verified(b"wrong-key").unwrap_err(),
            FrameError::AuthenticationFailed
        );

        // Tampered payload byte rejection
        frame[HEADER_LEN] ^= 0x01;
        let mut dec2 = FrameDecoder::new();
        dec2.push(&frame);
        assert_eq!(
            dec2.decode_next_verified(key).unwrap_err(),
            FrameError::AuthenticationFailed
        );

        // Unauthenticated frame rejected by decode_next_verified
        let plain = encode_frame(b"unauth").unwrap();
        let mut dec3 = FrameDecoder::new();
        dec3.push(&plain);
        assert_eq!(
            dec3.decode_next_verified(key).unwrap_err(),
            FrameError::MissingAuthTag
        );
    }

    #[test]
    fn framing_rejects_bad_magic_and_oversized_payload() {
        let mut bad = encode_frame(b"ok").unwrap();
        bad[0] = b'X';
        let mut dec = FrameDecoder::new();
        dec.push(&bad);
        assert_eq!(
            dec.decode_next().unwrap_err(),
            FrameError::InvalidMagic([b'X', b'V'])
        );

        assert_eq!(
            encode_frame_with_limit(b"12345", 4).unwrap_err(),
            FrameError::PayloadTooLarge { len: 5, max: 4 }
        );
    }

    #[test]
    fn endpoint_config_and_pairing_code_validation() {
        assert!(validate_pairing_code("000000").is_ok());
        assert!(validate_pairing_code("482910").is_ok());
        assert!(validate_pairing_code("12345").is_err());
        assert!(validate_pairing_code("1234567").is_err());
        assert!(validate_pairing_code("12345a").is_err());
        assert!(validate_pairing_code("12 456").is_err());

        let cfg =
            VoWlanEndpointConfig::new("100.64.0.12", 8443, true, "654321", EndpointMode::Tailscale)
                .unwrap();
        assert_eq!(cfg.socket_addr_string(), "100.64.0.12:8443");

        let v6 =
            VoWlanEndpointConfig::new("fd7a:115c:a1e0::1", 8443, true, "112233", EndpointMode::Lan)
                .unwrap();
        assert_eq!(v6.socket_addr_string(), "[fd7a:115c:a1e0::1]:8443");

        assert!(
            VoWlanEndpointConfig::new("", 8443, true, "112233", EndpointMode::Hotspot).is_err()
        );
        assert!(
            VoWlanEndpointConfig::new("192.168.1.1", 0, false, "112233", EndpointMode::Lan).is_err()
        );
    }
}
