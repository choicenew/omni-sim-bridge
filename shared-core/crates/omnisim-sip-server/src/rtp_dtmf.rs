// OmniSIM Bridge Source-Available Noncommercial License
// Copyright (c) 2026 choicenew. All rights reserved.
// See LICENSE in the repository root for full terms.

//! Uplink RTP jitter buffer (40 ms pre-buffer, 300 ms burst cap, single-packet
//! loss concealment) and RFC 4733 DTMF telephone-event codec, informed by
//! `robin0227/DJI-4G-N1-CellBridge`.

use std::collections::BTreeMap;

/// Default PCMU 8 kHz packetization interval (20 ms = 160 bytes).
pub const PCMU_FRAME_MS: u16 = 20;
pub const PCMU_FRAME_BYTES: usize = 160;
pub const DEFAULT_PREBUFFER_FRAMES: usize = 2; // 40 ms
pub const DEFAULT_MAX_BURST_FRAMES: usize = 15; // 300 ms

/// Sequence-ordered uplink RTP jitter buffer.
///
/// Drops duplicate and late packets, pre-buffers `prebuffer_frames` before
/// releasing audio, caps burst latency at `max_burst_frames`, and substitutes
/// an attenuated previous frame on a single missing sequence number.
#[derive(Debug, Clone)]
pub struct RtpJitterBuffer {
    prebuffer_frames: usize,
    max_burst_frames: usize,
    next_seq: Option<u16>,
    primed: bool,
    queue: BTreeMap<u16, Vec<u8>>,
    last_frame: Option<Vec<u8>>,
    dropped_late: u64,
    dropped_duplicate: u64,
    concealed: u64,
}

impl Default for RtpJitterBuffer {
    fn default() -> Self {
        Self::new(DEFAULT_PREBUFFER_FRAMES, DEFAULT_MAX_BURST_FRAMES)
    }
}

impl RtpJitterBuffer {
    pub fn new(prebuffer_frames: usize, max_burst_frames: usize) -> Self {
        Self {
            prebuffer_frames: prebuffer_frames.max(1),
            max_burst_frames: max_burst_frames.max(prebuffer_frames.max(1)),
            next_seq: None,
            primed: false,
            queue: BTreeMap::new(),
            last_frame: None,
            dropped_late: 0,
            dropped_duplicate: 0,
            concealed: 0,
        }
    }

    pub fn push(&mut self, seq: u16, payload: Vec<u8>) {
        if let Some(expected) = self.next_seq {
            // Wrap-aware signed distance: negative => late packet.
            let diff = seq.wrapping_sub(expected) as i16;
            if diff < 0 {
                self.dropped_late += 1;
                return;
            }
        }
        if self.queue.contains_key(&seq) {
            self.dropped_duplicate += 1;
            return;
        }
        self.queue.insert(seq, payload);

        if self.next_seq.is_none() {
            self.next_seq = Some(seq);
        }
        if !self.primed && self.queue.len() >= self.prebuffer_frames {
            self.primed = true;
        }

        // Enforce burst cap by dropping oldest buffered frames.
        while self.queue.len() > self.max_burst_frames {
            if let Some((&oldest_seq, _)) = self.queue.iter().next() {
                self.queue.remove(&oldest_seq);
                self.next_seq = Some(oldest_seq.wrapping_add(1));
                self.dropped_late += 1;
            }
        }
    }

    /// Pops the next ordered frame, returning `None` until pre-buffer is filled
    /// or when the buffer is empty with no prior frame to conceal.
    pub fn pop(&mut self) -> Option<Vec<u8>> {
        if !self.primed {
            return None;
        }
        let expected = self.next_seq?;
        if let Some(frame) = self.queue.remove(&expected) {
            self.next_seq = Some(expected.wrapping_add(1));
            self.last_frame = Some(frame.clone());
            return Some(frame);
        }

        // If a later packet is already queued, conceal the single missing frame
        // using the previous frame attenuated slightly (or silence for µ-law 0xFF).
        if !self.queue.is_empty() {
            self.next_seq = Some(expected.wrapping_add(1));
            self.concealed += 1;
            let plc = match &self.last_frame {
                Some(prev) => prev.iter().map(|&b| b | 0x01).collect(),
                None => vec![0xFF; PCMU_FRAME_BYTES],
            };
            return Some(plc);
        }

        None
    }

    pub fn stats(&self) -> (u64, u64, u64) {
        (self.dropped_late, self.dropped_duplicate, self.concealed)
    }

    pub fn len(&self) -> usize {
        self.queue.len()
    }

    pub fn is_empty(&self) -> bool {
        self.queue.is_empty()
    }
}

/// RFC 4733 DTMF telephone-event payload (4 bytes).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DtmfEvent {
    pub event: u8,
    pub end: bool,
    pub volume: u8,
    pub duration: u16,
}

impl DtmfEvent {
    pub const LEN: usize = 4;

    pub fn from_char(ch: char, end: bool, duration: u16) -> Option<Self> {
        let event = match ch {
            '0'..='9' => (ch as u8) - b'0',
            '*' => 10,
            '#' => 11,
            'A' | 'a' => 12,
            'B' | 'b' => 13,
            'C' | 'c' => 14,
            'D' | 'd' => 15,
            _ => return None,
        };
        Some(Self {
            event,
            end,
            volume: 10,
            duration,
        })
    }

    pub fn to_char(self) -> Option<char> {
        match self.event {
            0..=9 => Some((b'0' + self.event) as char),
            10 => Some('*'),
            11 => Some('#'),
            12 => Some('A'),
            13 => Some('B'),
            14 => Some('C'),
            15 => Some('D'),
            _ => None,
        }
    }

    pub fn encode(&self) -> [u8; Self::LEN] {
        let flags = ((self.end as u8) << 7) | (self.volume & 0x3F);
        let dur = self.duration.to_be_bytes();
        [self.event, flags, dur[0], dur[1]]
    }

    pub fn decode(bytes: &[u8]) -> Option<Self> {
        if bytes.len() < Self::LEN {
            return None;
        }
        Some(Self {
            event: bytes[0],
            end: (bytes[1] & 0x80) != 0,
            volume: bytes[1] & 0x3F,
            duration: u16::from_be_bytes([bytes[2], bytes[3]]),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jitter_buffer_reorders_dedups_and_conceals_single_loss() {
        let mut jb = RtpJitterBuffer::new(2, 15);
        jb.push(10, vec![1; 160]);
        assert!(jb.pop().is_none()); // still pre-buffering

        jb.push(12, vec![3; 160]); // out of order; seq 11 missing
        jb.push(12, vec![9; 160]); // duplicate
        assert_eq!(jb.pop(), Some(vec![1; 160]));
        assert_eq!(jb.pop().unwrap().len(), 160); // concealed seq 11
        assert_eq!(jb.pop(), Some(vec![3; 160])); // seq 12

        jb.push(9, vec![0; 160]); // late
        let (late, dup, concealed) = jb.stats();
        assert_eq!(late, 1);
        assert_eq!(dup, 1);
        assert_eq!(concealed, 1);
    }

    #[test]
    fn rfc4733_dtmf_round_trips_all_digits() {
        for ch in ['0', '1', '5', '9', '*', '#', 'A', 'D'] {
            let ev = DtmfEvent::from_char(ch, true, 160).unwrap();
            let raw = ev.encode();
            let decoded = DtmfEvent::decode(&raw).unwrap();
            assert_eq!(decoded, ev);
            assert_eq!(decoded.to_char(), Some(ch));
        }
        assert!(DtmfEvent::from_char('X', false, 80).is_none());
        assert!(DtmfEvent::decode(&[0, 1]).is_none());
    }
}
