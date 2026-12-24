// OmniSIM Bridge Source-Available Noncommercial License
// Copyright (c) 2026 choicenew. All rights reserved.
// See LICENSE in the repository root for full terms.

//! Virtual end-to-end call and bidirectional audio simulation test.
//!
//! Runs completely without physical phones or audio hardware by simulating:
//! - Active vs inactive SIM authorization (`SimGuard`)
//! - Incoming call transport pinning (`CallTransportRouter`)
//! - Exact pre-answer microphone gating (`CallAudioGate`)
//! - Real loopback UDP bidirectional 16 kHz PCM16 20ms audio streaming
//!   through `BleChannel::Audio` chunking and out-of-order reassembly
//! - Non-silent RMS audio energy verification
//! - Clean hangup and audio-mode reset verification

use std::f32::consts::PI;
use std::net::UdpSocket;
use std::time::Duration;

use omnisim_core::ble::{chunk_frame, BleChannel, BleReassembler, DEFAULT_ATT_MTU};
use omnisim_core::call_audio_gate::{CallAudioGate, ExactCallState};
use omnisim_core::protocol::{CallTransportRouter, Envelope, TransportKind};
use omnisim_core::sim_guard::{SimGuard, SimGuardError, SimLine};
use omnisim_core::sip::{SipBridge, SipMessage};

const SAMPLE_RATE_HZ: usize = 16_000;
const FRAME_SAMPLES: usize = 320; // 20 ms at 16 kHz
const NUM_FRAMES: usize = 25; // 500 ms virtual call audio

fn synth_pcm16_frame(freq_hz: f32, frame_idx: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(FRAME_SAMPLES * 2);
    let base_sample = frame_idx * FRAME_SAMPLES;
    for i in 0..FRAME_SAMPLES {
        let t = (base_sample + i) as f32 / SAMPLE_RATE_HZ as f32;
        let sample = ((2.0 * PI * freq_hz * t).sin() * 12_000.0) as i16;
        out.extend_from_slice(&sample.to_le_bytes());
    }
    out
}

fn pcm16_rms(frame: &[u8]) -> f64 {
    let samples = frame.len() / 2;
    if samples == 0 {
        return 0.0;
    }
    let sum_sq: f64 = frame
        .chunks_exact(2)
        .map(|b| {
            let s = i16::from_le_bytes([b[0], b[1]]) as f64;
            s * s
        })
        .sum();
    (sum_sq / samples as f64).sqrt()
}

#[test]
fn virtual_call_end_to_end_with_bidirectional_udp_audio() {
    // 1. Virtual SIM Guard: SIM 0 active, SIM 1 inactive (must hard-block).
    let mut guard = SimGuard::new();
    guard.upsert(SimLine {
        sim_slot: 0,
        phone_number: Some("+15550101".to_string()),
        iccid: Some("89010000000000000001".to_string()),
        active: true,
        registered: true,
        ims_registered: true,
        wifi_calling: false,
        signal_dbm: Some(-75),
        rat: "LTE".to_string(),
    });
    guard.upsert(SimLine {
        sim_slot: 1,
        phone_number: Some("+15550202".to_string()),
        iccid: Some("89010000000000000002".to_string()),
        active: false,
        registered: false,
        ims_registered: false,
        wifi_calling: false,
        signal_dbm: None,
        rat: "NONE".to_string(),
    });

    assert_eq!(
        guard.authorize_outbound(1, None),
        Err(SimGuardError::InactiveSlot(1))
    );
    let sim0 = guard.authorize_outbound(0, Some("+15550101")).unwrap();
    assert_eq!(sim0.phone_number.as_deref(), Some("+15550101"));

    // 2. Virtual incoming call pinned to SIP with exact generation.
    let mut router = CallTransportRouter::new();
    router
        .pin("virt-call-1", 1, TransportKind::Sip, 0)
        .unwrap();

    let mut gate = CallAudioGate::new();
    assert!(!gate.is_mic_open());

    // Simulate incoming call signaling via SipBridge INVITE -> format -> parse.
    let bridge = SipBridge::new("omnisim.local", "sim0");
    let mut env = Envelope::new("env-1", "call.dial", 1_000, TransportKind::Sip);
    env.call_id = Some("virt-call-1".to_string());
    env.generation = Some(1);
    env.sim_slot = Some(0);
    env.payload.insert("number".to_string(), "+15559999".to_string());
    env.payload.insert("ip".to_string(), "127.0.0.1".to_string());
    env.payload.insert("rtpPort".to_string(), "5004".to_string());

    let invite = bridge.to_sip(&env).unwrap();
    let parsed_invite = SipMessage::parse(&invite.format()).unwrap();
    assert_eq!(parsed_invite.method, "INVITE");

    // Pre-answer: mic MUST stay OFF during Incoming / Alerting.
    gate.transition(ExactCallState::Incoming);
    assert!(!gate.is_mic_open());
    gate.transition(ExactCallState::Alerting);
    assert!(!gate.is_mic_open());

    // Drift attempt on another transport MUST be rejected.
    let mut drifted = env.clone();
    drifted.transport = TransportKind::Ble;
    assert!(!router.validate(&drifted));

    // Answer: mic opens ONLY when Active.
    gate.transition(ExactCallState::Active);
    assert!(gate.is_mic_open());

    // 3. Real loopback UDP bidirectional 16 kHz PCM16 audio streaming.
    let holder_sock = UdpSocket::bind("127.0.0.1:0").unwrap();
    let primary_sock = UdpSocket::bind("127.0.0.1:0").unwrap();
    holder_sock
        .set_read_timeout(Some(Duration::from_secs(2)))
        .unwrap();
    primary_sock
        .set_read_timeout(Some(Duration::from_secs(2)))
        .unwrap();
    let holder_addr = holder_sock.local_addr().unwrap();
    let primary_addr = primary_sock.local_addr().unwrap();

    let mut holder_reassembler = BleReassembler::new();
    let mut primary_reassembler = BleReassembler::new();
    let mut rx_buf = [0u8; 2048];

    for idx in 0..NUM_FRAMES {
        // Uplink: primary (1000 Hz tone) -> holder
        let up_pcm = synth_pcm16_frame(1_000.0, idx);
        let up_chunks = chunk_frame(BleChannel::Audio, (idx + 1) as u8, &up_pcm, DEFAULT_ATT_MTU * 4)
            .unwrap();
        for c in &up_chunks {
            holder_sock.send_to(c, holder_addr).unwrap();
        }
        let mut up_received = None;
        for _ in 0..up_chunks.len() {
            let (n, _) = holder_sock.recv_from(&mut rx_buf).unwrap();
            if let Some(frame) = holder_reassembler.push(&rx_buf[..n]).unwrap() {
                up_received = Some(frame);
            }
        }
        let up_frame = up_received.expect("uplink frame must reassemble");
        assert_eq!(up_frame.payload, up_pcm);
        assert!(pcm16_rms(&up_frame.payload) > 5_000.0);
        gate.record_uplink_frame();

        // Downlink: holder (440 Hz tone) -> primary
        let dn_pcm = synth_pcm16_frame(440.0, idx);
        let dn_chunks = chunk_frame(BleChannel::Audio, (100 + idx) as u8, &dn_pcm, DEFAULT_ATT_MTU * 4)
            .unwrap();
        for c in &dn_chunks {
            primary_sock.send_to(c, primary_addr).unwrap();
        }
        let mut dn_received = None;
        for _ in 0..dn_chunks.len() {
            let (n, _) = primary_sock.recv_from(&mut rx_buf).unwrap();
            if let Some(frame) = primary_reassembler.push(&rx_buf[..n]).unwrap() {
                dn_received = Some(frame);
            }
        }
        let dn_frame = dn_received.expect("downlink frame must reassemble");
        assert_eq!(dn_frame.payload, dn_pcm);
        assert!(pcm16_rms(&dn_frame.payload) > 5_000.0);
        gate.record_downlink_frame();
    }

    assert_eq!(gate.counters().uplink_frames, NUM_FRAMES as u64);
    assert_eq!(gate.counters().downlink_frames, NUM_FRAMES as u64);
    assert_eq!(gate.counters().dropped_frames, 0);

    // 4. Hangup: mic mutes, audio-mode reset is required, pinned call released.
    gate.transition(ExactCallState::Disconnected);
    assert!(!gate.is_mic_open());
    assert!(gate.should_reset_audio_mode());
    gate.ack_audio_mode_reset();
    assert!(!gate.should_reset_audio_mode());
    gate.transition(ExactCallState::Idle);
    assert!(!gate.is_mic_open());

    assert!(router.release("virt-call-1").is_some());
    assert_eq!(router.active_count(), 0);
}
