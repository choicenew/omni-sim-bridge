//! Length-prefixed binary framing for TCP/TLS LAN, Hotspot, and Tailscale direct mode.
//!
//! Wire format:
//! - Magic: 2 bytes (`b"OV"`)
//! - Version: 1 byte (`1`)
//! - Flags: 1 byte (bit 0 = `FLAG_HMAC_PRESENT`)
//! - Payload length: 4 bytes big-endian `u32`
//! - Payload: `len` bytes
//! - Optional HMAC-SHA256 tag: 32 bytes (when `FLAG_HMAC_PRESENT` is set),
//!   computed over `[header (8 bytes) || payload]`.

use crate::hmac::{hmac_sha256, verify_hmac_sha256};

pub const FRAME_MAGIC: [u8; 2] = *b"OV";
pub const FRAME_VERSION: u8 = 1;
pub const HEADER_LEN: usize = 8;
pub const HMAC_TAG_LEN: usize = 32;
pub const FLAG_HMAC_PRESENT: u8 = 0x01;

/// Default maximum allowed payload size (16 MiB).
pub const DEFAULT_MAX_PAYLOAD_LEN: usize = 16 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FrameError {
    InvalidMagic([u8; 2]),
    UnsupportedVersion(u8),
    PayloadTooLarge { len: usize, max: usize },
    MissingAuthTag,
    AuthenticationFailed,
}

impl std::fmt::Display for FrameError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FrameError::InvalidMagic(m) => write!(f, "invalid frame magic: {m:?}"),
            FrameError::UnsupportedVersion(v) => write!(f, "unsupported frame version: {v}"),
            FrameError::PayloadTooLarge { len, max } => {
                write!(f, "frame payload length {len} exceeds maximum {max}")
            }
            FrameError::MissingAuthTag => write!(f, "frame is missing required HMAC tag"),
            FrameError::AuthenticationFailed => write!(f, "frame HMAC verification failed"),
        }
    }
}

impl std::error::Error for FrameError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecodedFrame {
    pub version: u8,
    pub flags: u8,
    pub payload: Vec<u8>,
    pub tag: Option<[u8; HMAC_TAG_LEN]>,
    raw_header: [u8; HEADER_LEN],
}

impl DecodedFrame {
    /// Returns true if this frame carries an HMAC-SHA256 authentication tag.
    pub fn is_authenticated(&self) -> bool {
        self.tag.is_some()
    }

    /// Verifies the frame's HMAC-SHA256 tag against `key`.
    pub fn verify_hmac(&self, key: &[u8]) -> Result<(), FrameError> {
        let Some(ref tag) = self.tag else {
            return Err(FrameError::MissingAuthTag);
        };
        let mut signed = Vec::with_capacity(HEADER_LEN + self.payload.len());
        signed.extend_from_slice(&self.raw_header);
        signed.extend_from_slice(&self.payload);
        if verify_hmac_sha256(key, &signed, tag) {
            Ok(())
        } else {
            Err(FrameError::AuthenticationFailed)
        }
    }
}

/// Encodes an unauthenticated length-prefixed frame with the default max payload limit.
pub fn encode_frame(payload: &[u8]) -> Result<Vec<u8>, FrameError> {
    encode_frame_with_limit(payload, DEFAULT_MAX_PAYLOAD_LEN)
}

/// Encodes an unauthenticated length-prefixed frame with an explicit max payload limit.
pub fn encode_frame_with_limit(payload: &[u8], max_payload_len: usize) -> Result<Vec<u8>, FrameError> {
    if payload.len() > max_payload_len {
        return Err(FrameError::PayloadTooLarge {
            len: payload.len(),
            max: max_payload_len,
        });
    }
    let len_u32 = u32::try_from(payload.len()).map_err(|_| FrameError::PayloadTooLarge {
        len: payload.len(),
        max: u32::MAX as usize,
    })?;

    let mut out = Vec::with_capacity(HEADER_LEN + payload.len());
    out.extend_from_slice(&FRAME_MAGIC);
    out.push(FRAME_VERSION);
    out.push(0); // flags
    out.extend_from_slice(&len_u32.to_be_bytes());
    out.extend_from_slice(payload);
    Ok(out)
}

/// Encodes a length-prefixed frame authenticated with HMAC-SHA256 over header + payload.
pub fn encode_authenticated_frame(payload: &[u8], key: &[u8]) -> Result<Vec<u8>, FrameError> {
    encode_authenticated_frame_with_limit(payload, key, DEFAULT_MAX_PAYLOAD_LEN)
}

/// Encodes an authenticated length-prefixed frame with an explicit max payload limit.
pub fn encode_authenticated_frame_with_limit(
    payload: &[u8],
    key: &[u8],
    max_payload_len: usize,
) -> Result<Vec<u8>, FrameError> {
    if payload.len() > max_payload_len {
        return Err(FrameError::PayloadTooLarge {
            len: payload.len(),
            max: max_payload_len,
        });
    }
    let len_u32 = u32::try_from(payload.len()).map_err(|_| FrameError::PayloadTooLarge {
        len: payload.len(),
        max: u32::MAX as usize,
    })?;

    let mut out = Vec::with_capacity(HEADER_LEN + payload.len() + HMAC_TAG_LEN);
    out.extend_from_slice(&FRAME_MAGIC);
    out.push(FRAME_VERSION);
    out.push(FLAG_HMAC_PRESENT);
    out.extend_from_slice(&len_u32.to_be_bytes());
    out.extend_from_slice(payload);

    let tag = hmac_sha256(key, &out);
    out.extend_from_slice(&tag);
    Ok(out)
}

/// Streaming decoder for length-prefixed VoWLAN frames.
#[derive(Debug, Clone)]
pub struct FrameDecoder {
    buf: Vec<u8>,
    max_payload_len: usize,
}

impl Default for FrameDecoder {
    fn default() -> Self {
        Self::new()
    }
}

impl FrameDecoder {
    pub fn new() -> Self {
        Self::with_max_payload(DEFAULT_MAX_PAYLOAD_LEN)
    }

    pub fn with_max_payload(max_payload_len: usize) -> Self {
        Self {
            buf: Vec::new(),
            max_payload_len,
        }
    }

    /// Appends bytes received from a TCP/TLS stream.
    pub fn push(&mut self, chunk: &[u8]) {
        self.buf.extend_from_slice(chunk);
    }

    /// Returns the number of buffered, unconsumed bytes.
    pub fn buffered_len(&self) -> usize {
        self.buf.len()
    }

    /// Attempts to decode the next complete frame from the buffer.
    /// Returns `Ok(None)` if more bytes are needed.
    pub fn decode_next(&mut self) -> Result<Option<DecodedFrame>, FrameError> {
        if self.buf.len() < HEADER_LEN {
            return Ok(None);
        }

        let magic = [self.buf[0], self.buf[1]];
        if magic != FRAME_MAGIC {
            return Err(FrameError::InvalidMagic(magic));
        }

        let version = self.buf[2];
        if version != FRAME_VERSION {
            return Err(FrameError::UnsupportedVersion(version));
        }

        let flags = self.buf[3];
        let payload_len =
            u32::from_be_bytes([self.buf[4], self.buf[5], self.buf[6], self.buf[7]]) as usize;

        if payload_len > self.max_payload_len {
            return Err(FrameError::PayloadTooLarge {
                len: payload_len,
                max: self.max_payload_len,
            });
        }

        let has_hmac = (flags & FLAG_HMAC_PRESENT) != 0;
        let total_len = HEADER_LEN + payload_len + if has_hmac { HMAC_TAG_LEN } else { 0 };
        if self.buf.len() < total_len {
            return Ok(None);
        }

        let mut raw_header = [0u8; HEADER_LEN];
        raw_header.copy_from_slice(&self.buf[..HEADER_LEN]);

        let payload_start = HEADER_LEN;
        let payload_end = HEADER_LEN + payload_len;
        let payload = self.buf[payload_start..payload_end].to_vec();

        let tag = if has_hmac {
            let mut t = [0u8; HMAC_TAG_LEN];
            t.copy_from_slice(&self.buf[payload_end..total_len]);
            Some(t)
        } else {
            None
        };

        self.buf.drain(..total_len);

        Ok(Some(DecodedFrame {
            version,
            flags,
            payload,
            tag,
            raw_header,
        }))
    }

    /// Decodes the next frame and requires a valid HMAC-SHA256 tag matching `key`.
    pub fn decode_next_verified(&mut self, key: &[u8]) -> Result<Option<Vec<u8>>, FrameError> {
        let Some(frame) = self.decode_next()? else {
            return Ok(None);
        };
        frame.verify_hmac(key)?;
        Ok(Some(frame.payload))
    }
}
