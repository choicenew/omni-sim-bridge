//! Zero-dependency core protocol, BLE framing, SIP bridge, and transport helpers
//! for OmniSIM Bridge.

pub mod modules;
pub mod call_audio_gate;
pub mod pairing;
pub mod sim_guard;

pub mod protocol {
    use std::collections::HashMap;

    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum TransportKind {
        Ble,
        VoWlan,
        Relay,
        Sip,
    }

    impl TransportKind {
        pub fn wire_name(&self) -> &'static str {
            match self {
                TransportKind::Ble => "ble",
                TransportKind::VoWlan => "vowlan",
                TransportKind::Relay => "relay",
                TransportKind::Sip => "sip",
            }
        }

        pub fn from_wire(value: &str) -> Result<Self, String> {
            match value {
                "ble" => Ok(TransportKind::Ble),
                "vowlan" => Ok(TransportKind::VoWlan),
                "relay" => Ok(TransportKind::Relay),
                "sip" => Ok(TransportKind::Sip),
                other => Err(format!("Unknown transport: {other}")),
            }
        }
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum AudioCodec {
        Opus16k,
        Pcm16_16k,
        Pcmu8k,
    }

    impl AudioCodec {
        pub fn sample_rate_hz(&self) -> u32 {
            match self {
                AudioCodec::Opus16k => 16_000,
                AudioCodec::Pcm16_16k => 16_000,
                AudioCodec::Pcmu8k => 8_000,
            }
        }

        pub fn frame_ms(&self) -> u32 {
            20
        }
    }

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct Envelope {
        pub v: u32,
        pub id: String,
        pub msg_type: String,
        pub ts: u64,
        pub transport: TransportKind,
        pub call_id: Option<String>,
        pub generation: Option<u32>,
        pub sim_slot: Option<u32>,
        pub payload: HashMap<String, String>,
    }

    impl Envelope {
        pub fn new(
            id: impl Into<String>,
            msg_type: impl Into<String>,
            ts: u64,
            transport: TransportKind,
        ) -> Self {
            Self {
                v: 1,
                id: id.into(),
                msg_type: msg_type.into(),
                ts,
                transport,
                call_id: None,
                generation: None,
                sim_slot: None,
                payload: HashMap::new(),
            }
        }
    }

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct PinnedCall {
        pub call_id: String,
        pub generation: u32,
        pub transport: TransportKind,
        pub sim_slot: u32,
    }

    /// Ensures each call stays pinned to a single transport and generation
    /// to prevent mid-call drift between BLE, VoWLAN, Relay, and SIP.
    #[derive(Debug, Default)]
    pub struct CallTransportRouter {
        active_calls: HashMap<String, PinnedCall>,
    }

    impl CallTransportRouter {
        pub fn new() -> Self {
            Self::default()
        }

        pub fn pin(
            &mut self,
            call_id: impl Into<String>,
            generation: u32,
            transport: TransportKind,
            sim_slot: u32,
        ) -> Result<PinnedCall, String> {
            let call_id = call_id.into();
            if let Some(existing) = self.active_calls.get(&call_id) {
                if existing.generation == generation && existing.transport == transport {
                    return Ok(existing.clone());
                }
                return Err(format!(
                    "Call {} is already pinned to {:?} (gen={})",
                    call_id, existing.transport, existing.generation
                ));
            }
            let pinned = PinnedCall {
                call_id: call_id.clone(),
                generation,
                transport,
                sim_slot,
            };
            self.active_calls.insert(call_id, pinned.clone());
            Ok(pinned)
        }

        pub fn validate(&self, envelope: &Envelope) -> bool {
            let Some(call_id) = envelope.call_id.as_deref() else {
                return true;
            };
            let Some(pinned) = self.active_calls.get(call_id) else {
                return true;
            };
            let Some(gen) = envelope.generation else {
                return false;
            };
            pinned.transport == envelope.transport && pinned.generation == gen
        }

        pub fn release(&mut self, call_id: &str) -> Option<PinnedCall> {
            self.active_calls.remove(call_id)
        }

        pub fn active_count(&self) -> usize {
            self.active_calls.len()
        }
    }
}

pub mod ble {
    use std::collections::HashMap;

    pub const DEFAULT_ATT_MTU: usize = 23;
    pub const ATT_HEADER_BYTES: usize = 3;
    pub const CHUNK_HEADER_BYTES: usize = 4;
    pub const MAX_CHUNKS: usize = 255;

    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    #[repr(u8)]
    pub enum BleChannel {
        Control = 0x01,
        Audio = 0x02,
    }

    impl BleChannel {
        pub fn from_wire_id(id: u8) -> Result<Self, String> {
            match id {
                0x01 => Ok(BleChannel::Control),
                0x02 => Ok(BleChannel::Audio),
                other => Err(format!("Unknown BLE channel id: {other}")),
            }
        }
    }

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct ReassembledBleFrame {
        pub channel: BleChannel,
        pub message_id: u8,
        pub payload: Vec<u8>,
    }

    /// Splits a payload into MTU-aware BLE GATT chunks.
    ///
    /// Wire format per chunk:
    /// `[0]` channel id, `[1]` message id, `[2]` chunk index, `[3]` total chunks, `[4..]` slice.
    pub fn chunk_frame(
        channel: BleChannel,
        message_id: u8,
        payload: &[u8],
        att_mtu: usize,
    ) -> Result<Vec<Vec<u8>>, String> {
        let min_mtu = ATT_HEADER_BYTES + CHUNK_HEADER_BYTES + 1;
        if att_mtu < min_mtu {
            return Err(format!("ATT MTU ({att_mtu}) too small; minimum is {min_mtu}"));
        }
        let max_payload = att_mtu - ATT_HEADER_BYTES - CHUNK_HEADER_BYTES;
        let total_chunks = if payload.is_empty() {
            1
        } else {
            payload.len().div_ceil(max_payload)
        };
        if total_chunks > MAX_CHUNKS {
            return Err(format!(
                "Payload of {} bytes requires {total_chunks} chunks (max {MAX_CHUNKS})",
                payload.len()
            ));
        }

        let mut chunks = Vec::with_capacity(total_chunks);
        for index in 0..total_chunks {
            let start = index * max_payload;
            let end = (start + max_payload).min(payload.len());
            let slice = if start < payload.len() {
                &payload[start..end]
            } else {
                &[]
            };
            let mut out = Vec::with_capacity(CHUNK_HEADER_BYTES + slice.len());
            out.push(channel as u8);
            out.push(message_id);
            out.push(index as u8);
            out.push(total_chunks as u8);
            out.extend_from_slice(slice);
            chunks.push(out);
        }
        Ok(chunks)
    }

    struct PendingMessage {
        total_chunks: usize,
        parts: Vec<Option<Vec<u8>>>,
        received_count: usize,
    }

    /// Reassembles MTU-sliced BLE GATT chunks (supports out-of-order and ignores duplicates).
    #[derive(Default)]
    pub struct BleReassembler {
        pending: HashMap<(BleChannel, u8), PendingMessage>,
    }

    impl BleReassembler {
        pub fn new() -> Self {
            Self::default()
        }

        pub fn push(&mut self, chunk: &[u8]) -> Result<Option<ReassembledBleFrame>, String> {
            if chunk.len() < CHUNK_HEADER_BYTES {
                return Err(format!("BLE chunk too short: {} bytes", chunk.len()));
            }
            let channel = BleChannel::from_wire_id(chunk[0])?;
            let message_id = chunk[1];
            let index = chunk[2] as usize;
            let total = chunk[3] as usize;
            if total == 0 || total > MAX_CHUNKS {
                return Err(format!("Invalid totalChunks: {total}"));
            }
            if index >= total {
                return Err(format!("Chunk index {index} out of range for total {total}"));
            }

            let slice = &chunk[CHUNK_HEADER_BYTES..];
            if total == 1 {
                return Ok(Some(ReassembledBleFrame {
                    channel,
                    message_id,
                    payload: slice.to_vec(),
                }));
            }

            let key = (channel, message_id);
            let entry = self.pending.entry(key).or_insert_with(|| PendingMessage {
                total_chunks: total,
                parts: vec![None; total],
                received_count: 0,
            });
            if entry.total_chunks != total {
                return Err(format!(
                    "Mismatched totalChunks for ({channel:?}, {message_id}): expected {}, got {total}",
                    entry.total_chunks
                ));
            }
            if entry.parts[index].is_none() {
                entry.parts[index] = Some(slice.to_vec());
                entry.received_count += 1;
            }
            if entry.received_count < entry.total_chunks {
                return Ok(None);
            }

            let completed = self.pending.remove(&key).unwrap();
            let mut payload = Vec::new();
            for part in completed.parts.into_iter().flatten() {
                payload.extend_from_slice(&part);
            }
            Ok(Some(ReassembledBleFrame {
                channel,
                message_id,
                payload,
            }))
        }

        pub fn pending_count(&self) -> usize {
            self.pending.len()
        }

        pub fn reset(&mut self) {
            self.pending.clear();
        }
    }
}

pub mod sip {
    use crate::protocol::{AudioCodec, Envelope, TransportKind};
    use std::collections::HashMap;

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct SipMessage {
        pub method: String,
        pub request_uri: String,
        pub headers: Vec<(String, String)>,
        pub body: String,
        pub status_code: Option<u16>,
        pub reason_phrase: Option<String>,
    }

    impl SipMessage {
        pub fn header(&self, name: &str) -> Option<&str> {
            self.headers
                .iter()
                .find(|(k, _)| k.eq_ignore_ascii_case(name))
                .map(|(_, v)| v.as_str())
        }

        pub fn format(&self) -> String {
            let mut out = String::new();
            if let Some(code) = self.status_code {
                let reason = self.reason_phrase.as_deref().unwrap_or("OK");
                out.push_str(&format!("SIP/2.0 {code} {reason}\r\n"));
            } else {
                out.push_str(&format!(
                    "{} {} SIP/2.0\r\n",
                    self.method.to_uppercase(),
                    self.request_uri
                ));
            }
            let mut has_content_length = false;
            for (k, v) in &self.headers {
                if k.eq_ignore_ascii_case("Content-Length") {
                    has_content_length = true;
                }
                out.push_str(&format!("{k}: {v}\r\n"));
            }
            if !has_content_length {
                out.push_str(&format!("Content-Length: {}\r\n", self.body.len()));
            }
            out.push_str("\r\n");
            out.push_str(&self.body);
            out
        }

        pub fn parse(raw: &str) -> Result<Self, String> {
            let normalized = raw.replace("\r\n", "\n");
            let (header_part, body_part) = match normalized.split_once("\n\n") {
                Some((h, b)) => (h, b.to_string()),
                None => (normalized.as_str(), String::new()),
            };
            let lines: Vec<&str> = header_part.lines().filter(|l| !l.is_empty()).collect();
            if lines.is_empty() {
                return Err("Empty SIP message".to_string());
            }
            let start = lines[0].trim();
            let mut headers = Vec::new();
            for line in &lines[1..] {
                let (k, v) = line
                    .split_once(':')
                    .ok_or_else(|| format!("Malformed SIP header: {line}"))?;
                headers.push((k.trim().to_string(), v.trim().to_string()));
            }

            if let Some(rest) = start.strip_prefix("SIP/2.0 ") {
                let mut parts = rest.splitn(2, ' ');
                let code: u16 = parts
                    .next()
                    .ok_or_else(|| format!("Malformed SIP status line: {start}"))?
                    .parse()
                    .map_err(|_| format!("Invalid SIP status code in: {start}"))?;
                let reason = parts.next().unwrap_or("").to_string();
                let method = headers
                    .iter()
                    .find(|(k, _)| k.eq_ignore_ascii_case("CSeq"))
                    .and_then(|(_, v)| v.split_whitespace().nth(1))
                    .unwrap_or("")
                    .to_string();
                Ok(Self {
                    method,
                    request_uri: String::new(),
                    headers,
                    body: body_part,
                    status_code: Some(code),
                    reason_phrase: Some(reason),
                })
            } else {
                let mut parts = start.splitn(3, ' ');
                let method = parts
                    .next()
                    .ok_or_else(|| format!("Malformed SIP request line: {start}"))?
                    .to_uppercase();
                let request_uri = parts
                    .next()
                    .ok_or_else(|| format!("Malformed SIP request line: {start}"))?
                    .to_string();
                let version = parts
                    .next()
                    .ok_or_else(|| format!("Malformed SIP request line: {start}"))?;
                if !version.starts_with("SIP/") {
                    return Err(format!("Invalid SIP version: {version}"));
                }
                Ok(Self {
                    method,
                    request_uri,
                    headers,
                    body: body_part,
                    status_code: None,
                    reason_phrase: None,
                })
            }
        }
    }

    pub fn generate_sdp_offer(
        session_ip: &str,
        rtp_port: u16,
        codecs: &[AudioCodec],
        session_id: u64,
    ) -> Result<String, String> {
        let mut pts = Vec::new();
        let mut rtpmaps = Vec::new();
        for codec in codecs {
            match codec {
                AudioCodec::Pcmu8k => {
                    pts.push("0");
                    rtpmaps.push("a=rtpmap:0 PCMU/8000");
                }
                AudioCodec::Opus16k => {
                    pts.push("111");
                    rtpmaps.push("a=rtpmap:111 opus/48000/2");
                }
                AudioCodec::Pcm16_16k => {}
            }
        }
        if pts.is_empty() {
            return Err("No SIP-compatible codecs specified".to_string());
        }
        let mut out = String::new();
        out.push_str("v=0\r\n");
        out.push_str(&format!("o=- {session_id} {session_id} IN IP4 {session_ip}\r\n"));
        out.push_str("s=OmniSIM\r\n");
        out.push_str(&format!("c=IN IP4 {session_ip}\r\n"));
        out.push_str("t=0 0\r\n");
        out.push_str(&format!("m=audio {rtp_port} RTP/AVP {}\r\n", pts.join(" ")));
        for line in rtpmaps {
            out.push_str(line);
            out.push_str("\r\n");
        }
        out.push_str("a=sendrecv\r\n");
        Ok(out)
    }

    pub fn generate_sdp_answer(
        session_ip: &str,
        rtp_port: u16,
        selected_codec: AudioCodec,
        session_id: u64,
    ) -> Result<String, String> {
        generate_sdp_offer(session_ip, rtp_port, &[selected_codec], session_id)
    }

    pub struct SipBridge {
        domain: String,
        local_user: String,
    }

    impl SipBridge {
        pub fn new(domain: impl Into<String>, local_user: impl Into<String>) -> Self {
            Self {
                domain: domain.into(),
                local_user: local_user.into(),
            }
        }

        pub fn to_sip(&self, envelope: &Envelope) -> Option<SipMessage> {
            let number = envelope
                .payload
                .get("number")
                .or_else(|| envelope.payload.get("to"))
                .map(String::as_str)
                .unwrap_or("");
            let uri = if number.is_empty() {
                format!("sip:{}", self.domain)
            } else {
                format!("sip:{number}@{}", self.domain)
            };
            let mut headers = vec![
                ("From".to_string(), format!("<sip:{}@{}>", self.local_user, self.domain)),
                ("To".to_string(), format!("<{uri}>")),
                (
                    "Call-ID".to_string(),
                    envelope.call_id.clone().unwrap_or_else(|| envelope.id.clone()),
                ),
                ("X-OmniSIM-Slot".to_string(), envelope.sim_slot.unwrap_or(0).to_string()),
                ("X-OmniSIM-Gen".to_string(), envelope.generation.unwrap_or(0).to_string()),
            ];

            match envelope.msg_type.as_str() {
                "sip.register" => {
                    let expires = envelope
                        .payload
                        .get("expires")
                        .cloned()
                        .unwrap_or_else(|| "3600".to_string());
                    headers.push(("Expires".to_string(), expires));
                    Some(SipMessage {
                        method: "REGISTER".to_string(),
                        request_uri: format!("sip:{}", self.domain),
                        headers,
                        body: String::new(),
                        status_code: None,
                        reason_phrase: None,
                    })
                }
                "call.dial" => {
                    let body = match (
                        envelope.payload.get("ip"),
                        envelope.payload.get("rtpPort").and_then(|p| p.parse::<u16>().ok()),
                    ) {
                        (Some(ip), Some(port)) => {
                            generate_sdp_offer(ip, port, &[AudioCodec::Pcmu8k, AudioCodec::Opus16k], 1)
                                .unwrap_or_default()
                        }
                        _ => String::new(),
                    };
                    headers.push(("Content-Type".to_string(), "application/sdp".to_string()));
                    Some(SipMessage {
                        method: "INVITE".to_string(),
                        request_uri: uri,
                        headers,
                        body,
                        status_code: None,
                        reason_phrase: None,
                    })
                }
                "call.accept" | "call.ok" => {
                    let body = match (
                        envelope.payload.get("ip"),
                        envelope.payload.get("rtpPort").and_then(|p| p.parse::<u16>().ok()),
                    ) {
                        (Some(ip), Some(port)) => {
                            generate_sdp_answer(ip, port, AudioCodec::Pcmu8k, 1).unwrap_or_default()
                        }
                        _ => String::new(),
                    };
                    if !body.is_empty() {
                        headers.push(("Content-Type".to_string(), "application/sdp".to_string()));
                    }
                    Some(SipMessage {
                        method: "INVITE".to_string(),
                        request_uri: String::new(),
                        headers,
                        body,
                        status_code: Some(200),
                        reason_phrase: Some("OK".to_string()),
                    })
                }
                "call.hangup" => Some(SipMessage {
                    method: "BYE".to_string(),
                    request_uri: uri,
                    headers,
                    body: String::new(),
                    status_code: None,
                    reason_phrase: None,
                }),
                "call.cancel" => Some(SipMessage {
                    method: "CANCEL".to_string(),
                    request_uri: uri,
                    headers,
                    body: String::new(),
                    status_code: None,
                    reason_phrase: None,
                }),
                "call.dtmf" => {
                    let digit = envelope.payload.get("digit")?;
                    headers.push(("Content-Type".to_string(), "application/dtmf-relay".to_string()));
                    Some(SipMessage {
                        method: "INFO".to_string(),
                        request_uri: uri,
                        headers,
                        body: format!("Signal={digit}\r\nDuration=160\r\n"),
                        status_code: None,
                        reason_phrase: None,
                    })
                }
                "sms.send" => {
                    headers.push(("Content-Type".to_string(), "text/plain; charset=utf-8".to_string()));
                    Some(SipMessage {
                        method: "MESSAGE".to_string(),
                        request_uri: uri,
                        headers,
                        body: envelope.payload.get("body").cloned().unwrap_or_default(),
                        status_code: None,
                        reason_phrase: None,
                    })
                }
                _ => None,
            }
        }

        pub fn from_sip(&self, message: &SipMessage, now_ms: u64) -> Option<Envelope> {
            let call_id = message.header("Call-ID")?.to_string();
            let sim_slot = message.header("X-OmniSIM-Slot").and_then(|s| s.parse().ok()).unwrap_or(0);
            let generation = message.header("X-OmniSIM-Gen").and_then(|s| s.parse().ok()).unwrap_or(0);
            let from = message.header("From").unwrap_or("").to_string();

            if let Some(code) = message.status_code {
                return if code == 200 {
                    let mut payload = HashMap::new();
                    if !message.body.is_empty() {
                        payload.insert("sdp".to_string(), message.body.clone());
                    }
                    Some(Envelope {
                        v: 1,
                        id: format!("sip-{now_ms}"),
                        msg_type: "call.accepted".to_string(),
                        ts: now_ms,
                        transport: TransportKind::Sip,
                        call_id: Some(call_id),
                        generation: Some(generation),
                        sim_slot: Some(sim_slot),
                        payload,
                    })
                } else {
                    None
                };
            }

            let mut payload = HashMap::new();
            let msg_type = match message.method.to_uppercase().as_str() {
                "REGISTER" => {
                    payload.insert("from".to_string(), from);
                    payload.insert(
                        "expires".to_string(),
                        message.header("Expires").unwrap_or("3600").to_string(),
                    );
                    "sip.register"
                }
                "INVITE" => {
                    payload.insert("from".to_string(), from);
                    if !message.body.is_empty() {
                        payload.insert("sdp".to_string(), message.body.clone());
                    }
                    "call.incoming"
                }
                "BYE" | "CANCEL" => "call.hangup",
                "INFO" => {
                    let signal = message
                        .body
                        .lines()
                        .find_map(|line| line.strip_prefix("Signal="))
                        .map(|s| s.trim().to_string())?;
                    payload.insert("digit".to_string(), signal);
                    "call.dtmf"
                }
                "MESSAGE" => {
                    payload.insert("from".to_string(), from);
                    payload.insert("body".to_string(), message.body.clone());
                    "sms.incoming"
                }
                _ => return None,
            };

            Some(Envelope {
                v: 1,
                id: format!("sip-{now_ms}"),
                msg_type: msg_type.to_string(),
                ts: now_ms,
                transport: TransportKind::Sip,
                call_id: Some(call_id),
                generation: Some(generation),
                sim_slot: Some(sim_slot),
                payload,
            })
        }
    }
}

pub mod transport {
    /// Exponential backoff helper used by BLE and Relay reconnection loops (1s..16s).
    pub struct ReconnectBackoff;

    impl ReconnectBackoff {
        const STEPS_MS: [u64; 5] = [1_000, 2_000, 4_000, 8_000, 16_000];

        pub fn delay_ms(attempt: usize) -> u64 {
            let idx = attempt.min(Self::STEPS_MS.len() - 1);
            Self::STEPS_MS[idx]
        }
    }
}

#[cfg(test)]
mod tests {
    use super::ble::{chunk_frame, BleChannel, BleReassembler, DEFAULT_ATT_MTU};
    use super::protocol::{AudioCodec, CallTransportRouter, Envelope, TransportKind};
    use super::sip::{generate_sdp_answer, generate_sdp_offer, SipBridge, SipMessage};
    use super::transport::ReconnectBackoff;

    #[test]
    fn transport_kind_wire_roundtrip() {
        for kind in [
            TransportKind::Ble,
            TransportKind::VoWlan,
            TransportKind::Relay,
            TransportKind::Sip,
        ] {
            assert_eq!(TransportKind::from_wire(kind.wire_name()).unwrap(), kind);
        }
        assert!(TransportKind::from_wire("unknown").is_err());
    }

    #[test]
    fn router_pins_validates_and_releases() {
        let mut router = CallTransportRouter::new();
        let pinned = router.pin("c1", 1, TransportKind::Ble, 0).unwrap();
        assert_eq!(pinned.transport, TransportKind::Ble);
        assert_eq!(router.active_count(), 1);

        // Idempotent re-pin
        assert!(router.pin("c1", 1, TransportKind::Ble, 0).is_ok());
        // Conflicting transport or generation rejected
        assert!(router.pin("c1", 1, TransportKind::VoWlan, 0).is_err());
        assert!(router.pin("c1", 2, TransportKind::Ble, 0).is_err());

        let mut env = Envelope::new("e1", "call.dtmf", 100, TransportKind::Ble);
        env.call_id = Some("c1".to_string());
        env.generation = Some(1);
        assert!(router.validate(&env));

        env.transport = TransportKind::Relay;
        assert!(!router.validate(&env));

        env.transport = TransportKind::Ble;
        env.generation = Some(2);
        assert!(!router.validate(&env));

        env.generation = None;
        assert!(!router.validate(&env));

        assert!(router.release("c1").is_some());
        assert_eq!(router.active_count(), 0);
    }

    #[test]
    fn ble_chunk_and_reassemble_out_of_order_with_duplicates() {
        let payload: Vec<u8> = (0..50).map(|i| (i * 3) as u8).collect();
        let chunks = chunk_frame(BleChannel::Control, 7, &payload, DEFAULT_ATT_MTU).unwrap();
        assert_eq!(chunks.len(), 4);

        let mut reassembler = BleReassembler::new();
        assert!(reassembler.push(&chunks[0]).unwrap().is_none());
        assert!(reassembler.push(&chunks[2]).unwrap().is_none());
        assert!(reassembler.push(&chunks[1]).unwrap().is_none());
        assert!(reassembler.push(&chunks[1]).unwrap().is_none()); // duplicate ignored

        let done = reassembler.push(&chunks[3]).unwrap().unwrap();
        assert_eq!(done.channel, BleChannel::Control);
        assert_eq!(done.message_id, 7);
        assert_eq!(done.payload, payload);
        assert_eq!(reassembler.pending_count(), 0);
    }

    #[test]
    fn ble_single_chunk_and_errors() {
        let audio = vec![42u8; 160];
        let chunks = chunk_frame(BleChannel::Audio, 9, &audio, 247).unwrap();
        assert_eq!(chunks.len(), 1);
        let mut reassembler = BleReassembler::new();
        let frame = reassembler.push(&chunks[0]).unwrap().unwrap();
        assert_eq!(frame.channel, BleChannel::Audio);
        assert_eq!(frame.payload, audio);

        assert!(chunk_frame(BleChannel::Control, 1, &[], 7).is_err());
        assert!(reassembler.push(&[0x01, 0x02]).is_err());
    }

    #[test]
    fn sip_sdp_offer_and_answer() {
        let offer = generate_sdp_offer("10.0.0.5", 40000, &[AudioCodec::Pcmu8k, AudioCodec::Opus16k], 1).unwrap();
        assert!(offer.contains("m=audio 40000 RTP/AVP 0 111"));
        assert!(offer.contains("a=rtpmap:0 PCMU/8000"));
        assert!(offer.contains("a=rtpmap:111 opus/48000/2"));

        let answer = generate_sdp_answer("10.0.0.6", 40002, AudioCodec::Opus16k, 1).unwrap();
        assert!(answer.contains("m=audio 40002 RTP/AVP 111"));
    }

    #[test]
    fn sip_bridge_format_parse_roundtrip() {
        let bridge = SipBridge::new("omnisim.local", "sim0");

        let mut dial = Envelope::new("e1", "call.dial", 10, TransportKind::Sip);
        dial.call_id = Some("call-1".to_string());
        dial.generation = Some(2);
        dial.sim_slot = Some(1);
        dial.payload.insert("number".to_string(), "+15550100".to_string());
        dial.payload.insert("ip".to_string(), "192.168.1.2".to_string());
        dial.payload.insert("rtpPort".to_string(), "5004".to_string());

        let invite = bridge.to_sip(&dial).unwrap();
        let parsed_invite = SipMessage::parse(&invite.format()).unwrap();
        assert_eq!(parsed_invite.method, "INVITE");
        assert_eq!(parsed_invite.header("X-OmniSIM-Slot"), Some("1"));
        assert_eq!(parsed_invite.header("X-OmniSIM-Gen"), Some("2"));

        let incoming = bridge.from_sip(&parsed_invite, 11).unwrap();
        assert_eq!(incoming.msg_type, "call.incoming");
        assert_eq!(incoming.call_id.as_deref(), Some("call-1"));
        assert_eq!(incoming.sim_slot, Some(1));
        assert_eq!(incoming.generation, Some(2));

        let mut ok_env = Envelope::new("e2", "call.accept", 12, TransportKind::Sip);
        ok_env.call_id = Some("call-1".to_string());
        let ok_msg = bridge.to_sip(&ok_env).unwrap();
        let parsed_ok = SipMessage::parse(&ok_msg.format()).unwrap();
        assert_eq!(parsed_ok.status_code, Some(200));
        assert_eq!(bridge.from_sip(&parsed_ok, 13).unwrap().msg_type, "call.accepted");

        let mut dtmf = Envelope::new("e3", "call.dtmf", 14, TransportKind::Sip);
        dtmf.call_id = Some("call-1".to_string());
        dtmf.payload.insert("digit".to_string(), "#".to_string());
        let info = bridge.to_sip(&dtmf).unwrap();
        let parsed_info = SipMessage::parse(&info.format()).unwrap();
        let dtmf_in = bridge.from_sip(&parsed_info, 15).unwrap();
        assert_eq!(dtmf_in.msg_type, "call.dtmf");
        assert_eq!(dtmf_in.payload.get("digit").map(String::as_str), Some("#"));
    }

    #[test]
    fn reconnect_backoff_schedule() {
        assert_eq!(ReconnectBackoff::delay_ms(0), 1_000);
        assert_eq!(ReconnectBackoff::delay_ms(1), 2_000);
        assert_eq!(ReconnectBackoff::delay_ms(2), 4_000);
        assert_eq!(ReconnectBackoff::delay_ms(3), 8_000);
        assert_eq!(ReconnectBackoff::delay_ms(4), 16_000);
        assert_eq!(ReconnectBackoff::delay_ms(99), 16_000);
    }
}
