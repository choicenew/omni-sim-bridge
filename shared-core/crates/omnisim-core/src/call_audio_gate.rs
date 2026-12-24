//! OmniSIM Bridge Source-Available Noncommercial License.
//! Copyright (c) 2026 choicenew. All rights reserved.
//!
//! Exact call-state microphone gating (OFFHOOK never implies answered) and
//! counter-only audio diagnostics adapted from PhoneLink's `CallState.java`
//! and `AudioCounters.java`.

/// Precise cellular call state. Only [`ExactCallState::Active`] opens the uplink mic.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ExactCallState {
    Idle,
    Dialing,
    Alerting,
    Incoming,
    Active,
    Holding,
    Disconnected,
}

/// Counter-only audio diagnostics (never retains speech samples).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AudioCounters {
    pub uplink_frames: u64,
    pub downlink_frames: u64,
    pub dropped_frames: u64,
}

/// Enforces pre-answer microphone muting and post-call audio-mode reset.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallAudioGate {
    state: ExactCallState,
    user_muted: bool,
    reset_pending: bool,
    counters: AudioCounters,
}

impl Default for CallAudioGate {
    fn default() -> Self {
        Self::new()
    }
}

impl CallAudioGate {
    pub fn new() -> Self {
        Self {
            state: ExactCallState::Idle,
            user_muted: false,
            reset_pending: false,
            counters: AudioCounters::default(),
        }
    }

    pub fn state(&self) -> ExactCallState {
        self.state
    }

    pub fn counters(&self) -> AudioCounters {
        self.counters
    }

    pub fn set_user_muted(&mut self, muted: bool) {
        self.user_muted = muted;
    }

    pub fn is_user_muted(&self) -> bool {
        self.user_muted
    }

    /// Advances the gate to `next`.
    /// Transitioning from a non-idle call state into `Idle` or `Disconnected`
    /// flags `should_reset_audio_mode()` so ringtone/SMS volume is restored.
    pub fn transition(&mut self, next: ExactCallState) {
        let was_in_call = !matches!(self.state, ExactCallState::Idle | ExactCallState::Disconnected);
        let now_ended = matches!(next, ExactCallState::Idle | ExactCallState::Disconnected);
        if was_in_call && now_ended {
            self.reset_pending = true;
            self.user_muted = false;
        }
        self.state = next;
    }

    /// Returns `true` only when the call is precisely `Active` and not user-muted.
    /// Ringing, dialing, alerting, holding, idle, and disconnected states keep the mic muted.
    pub fn is_mic_open(&self) -> bool {
        self.state == ExactCallState::Active && !self.user_muted
    }

    /// Returns `true` when the platform should reset `AudioManager` back to `MODE_NORMAL`
    /// after a call ends.
    pub fn should_reset_audio_mode(&self) -> bool {
        self.reset_pending
    }

    /// Marks the platform audio-mode reset as completed.
    pub fn ack_audio_mode_reset(&mut self) {
        self.reset_pending = false;
    }

    /// Records an uplink audio frame attempt. Returns `true` if allowed through the gate,
    /// or `false` (incrementing `dropped_frames`) when the mic gate is closed.
    pub fn record_uplink_frame(&mut self) -> bool {
        if self.is_mic_open() {
            self.counters.uplink_frames += 1;
            true
        } else {
            self.counters.dropped_frames += 1;
            false
        }
    }

    pub fn record_downlink_frame(&mut self) {
        self.counters.downlink_frames += 1;
    }

    pub fn record_dropped_frame(&mut self) {
        self.counters.dropped_frames += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mic_stays_muted_until_exact_active_state() {
        let mut gate = CallAudioGate::new();
        assert!(!gate.is_mic_open());
        assert!(!gate.record_uplink_frame());

        for non_active in [
            ExactCallState::Dialing,
            ExactCallState::Alerting,
            ExactCallState::Incoming,
            ExactCallState::Holding,
        ] {
            gate.transition(non_active);
            assert!(!gate.is_mic_open(), "mic must stay muted in {non_active:?}");
            assert!(!gate.record_uplink_frame());
        }

        gate.transition(ExactCallState::Active);
        assert!(gate.is_mic_open());
        assert!(gate.record_uplink_frame());
        gate.record_downlink_frame();

        gate.set_user_muted(true);
        assert!(!gate.is_mic_open());
        assert!(!gate.record_uplink_frame());

        assert_eq!(
            gate.counters(),
            AudioCounters {
                uplink_frames: 1,
                downlink_frames: 1,
                dropped_frames: 6,
            }
        );
    }

    #[test]
    fn flags_audio_mode_reset_on_hangup_or_idle() {
        let mut gate = CallAudioGate::new();
        assert!(!gate.should_reset_audio_mode());

        gate.transition(ExactCallState::Dialing);
        gate.transition(ExactCallState::Active);
        gate.set_user_muted(true);
        assert!(!gate.should_reset_audio_mode());

        gate.transition(ExactCallState::Disconnected);
        assert!(!gate.is_mic_open());
        assert!(!gate.is_user_muted());
        assert!(gate.should_reset_audio_mode());

        gate.ack_audio_mode_reset();
        assert!(!gate.should_reset_audio_mode());

        // Transitioning from Disconnected -> Idle should not re-trigger reset.
        gate.transition(ExactCallState::Idle);
        assert!(!gate.should_reset_audio_mode());
    }
}
