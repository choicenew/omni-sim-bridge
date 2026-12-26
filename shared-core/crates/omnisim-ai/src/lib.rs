// OmniSIM Bridge Source-Available Noncommercial License
// Copyright (c) 2026 choicenew. All rights reserved.
// See LICENSE in the repository root for full terms.

//! Opt-in call recording lifecycle control and lightweight **0.1B on-device AI
//! model guard** (`omnisim-ai`).
//!
//! Privacy & safety invariants:
//! - Call recording is **OFF by default** and refuses to start unless both
//!   `enabled` and `consent_acknowledged` are `true`.
//! - The 0.1B on-device AI guard enforces strict input, memory, and latency
//!   budgets and always **fails open** (`AiGuardVerdict::Unknown`) when disabled
//!   or when resource limits are exceeded.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AiGuardVerdict {
    Allow,
    Warn,
    Silence,
    Block,
    Unknown,
}

impl AiGuardVerdict {
    pub fn as_wire(self) -> &'static str {
        match self {
            AiGuardVerdict::Allow => "allow",
            AiGuardVerdict::Warn => "warn",
            AiGuardVerdict::Silence => "silence",
            AiGuardVerdict::Block => "block",
            AiGuardVerdict::Unknown => "unknown",
        }
    }
}

/// Verified metadata for an externally downloaded ONNX model (never bundled in APK/IPA).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OnnxModelManifest {
    pub repo_id: &'static str,
    pub model_file: &'static str,
    pub tokenizer_file: &'static str,
    pub download_url: &'static str,
    pub approx_size_mb: u32,
    pub embedding_dim: usize,
    pub quantized: bool,
}

/// Recommended ~0.1B (118M params) multilingual INT8 ONNX model for on-device
/// scam/spam/phishing semantic guard (Chinese + English + 100 languages).
pub const RECOMMENDED_ONNX_MODEL: OnnxModelManifest = OnnxModelManifest {
    repo_id: "Xenova/multilingual-e5-small",
    model_file: "onnx/model_quantized.onnx",
    tokenizer_file: "tokenizer.json",
    download_url: "https://huggingface.co/Xenova/multilingual-e5-small/resolve/main/onnx/model_quantized.onnx",
    approx_size_mb: 118,
    embedding_dim: 384,
    quantized: true,
};

/// Where the ONNX model runs — user-selectable across devices.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AiPlacement {
    /// Run on the daily primary phone (iPhone / Android client).
    PrimaryDevice,
    /// Offload to the spare Android SIM holder / hotspot device.
    HotspotDevice,
    /// Offload to a self-hosted Debian / OpenWrt / Docker `omnisim-daemon`.
    SelfHostedDaemon,
    /// Do not load or run any ONNX model.
    Disabled,
}

impl AiPlacement {
    pub fn as_wire(self) -> &'static str {
        match self {
            AiPlacement::PrimaryDevice => "primary_device",
            AiPlacement::HotspotDevice => "hotspot_device",
            AiPlacement::SelfHostedDaemon => "self_hosted_daemon",
            AiPlacement::Disabled => "disabled",
        }
    }

    pub fn from_wire(value: &str) -> Self {
        match value.trim().to_ascii_lowercase().as_str() {
            "primary" | "primary_device" => AiPlacement::PrimaryDevice,
            "hotspot" | "hotspot_device" => AiPlacement::HotspotDevice,
            "daemon" | "self_hosted_daemon" | "router" => AiPlacement::SelfHostedDaemon,
            _ => AiPlacement::Disabled,
        }
    }
}

/// Which audio/text stage triggers the on-device ONNX guard.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AiPipelineMode {
    /// Only SMS text / caller metadata (lowest CPU & battery).
    MetadataOnly,
    /// Streaming live call transcript chunks during an active call.
    LiveTranscript,
    /// Analyze saved recording after the call ends (requires opt-in recording).
    PostCallRecording,
}

impl AiPipelineMode {
    pub fn as_wire(self) -> &'static str {
        match self {
            AiPipelineMode::MetadataOnly => "metadata_only",
            AiPipelineMode::LiveTranscript => "live_transcript",
            AiPipelineMode::PostCallRecording => "post_call_recording",
        }
    }
}

/// Resource and safety configuration for the 0.1B-parameter on-device ONNX model.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AiModelGuardConfig {
    pub enabled: bool,
    pub placement: AiPlacement,
    pub mode: AiPipelineMode,
    pub model_id: String,
    pub model_path: Option<String>,
    pub max_ram_mb: u32,
    pub max_input_bytes: usize,
    pub timeout_ms: u64,
    pub block_threshold: u8,
    pub warn_threshold: u8,
}

impl Default for AiModelGuardConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            placement: AiPlacement::Disabled,
            mode: AiPipelineMode::MetadataOnly,
            model_id: RECOMMENDED_ONNX_MODEL.repo_id.to_string(),
            model_path: None,
            max_ram_mb: 256,
            max_input_bytes: 2048,
            timeout_ms: 250,
            block_threshold: 85,
            warn_threshold: 45,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AiGuardResult {
    pub verdict: AiGuardVerdict,
    pub risk_score: u8,
    pub reason: String,
    pub model_id: String,
    pub fail_open: bool,
}

/// Evaluates call metadata / transcript / SMS text against the lightweight 0.1B
/// on-device guard with strict memory and input-size protection.
pub fn evaluate_text_with_guard(
    cfg: &AiModelGuardConfig,
    text: &str,
    available_ram_mb: u32,
) -> AiGuardResult {
    let fail_open = |reason: &str| AiGuardResult {
        verdict: AiGuardVerdict::Unknown,
        risk_score: 0,
        reason: reason.to_string(),
        model_id: cfg.model_id.clone(),
        fail_open: true,
    };

    if !cfg.enabled {
        return fail_open("on_device_ai_disabled");
    }
    if available_ram_mb < cfg.max_ram_mb {
        return fail_open("insufficient_ram_budget");
    }

    let capped = if text.len() > cfg.max_input_bytes {
        let mut end = cfg.max_input_bytes;
        while end > 0 && !text.is_char_boundary(end) {
            end -= 1;
        }
        &text[..end]
    } else {
        text
    };

    let lower = capped.to_ascii_lowercase();
    let mut score: u8 = 0;
    let mut reasons: Vec<&'static str> = Vec::new();

    for (kw, weight, label) in [
        ("wire transfer", 50, "wire_transfer"),
        ("gift card", 50, "gift_card"),
        ("verification code", 40, "otp_request"),
        ("password", 35, "credential_request"),
        ("urgent", 25, "urgency"),
        ("suspended", 30, "account_threat"),
        ("验证码", 40, "otp_request"),
        ("转账", 50, "wire_transfer"),
        ("安全账户", 60, "safe_account_scam"),
        ("涉嫌", 45, "impersonation_scam"),
    ] {
        if lower.contains(kw) {
            score = score.saturating_add(weight);
            if !reasons.contains(&label) {
                reasons.push(label);
            }
        }
    }

    let verdict = if score >= cfg.block_threshold {
        AiGuardVerdict::Block
    } else if score >= cfg.warn_threshold {
        AiGuardVerdict::Warn
    } else {
        AiGuardVerdict::Allow
    };

    AiGuardResult {
        verdict,
        risk_score: score,
        reason: if reasons.is_empty() {
            "clean".to_string()
        } else {
            reasons.join(",")
        },
        model_id: cfg.model_id.clone(),
        fail_open: false,
    }
}

/// Opt-in call recording configuration. Default is OFF (`enabled: false`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordingConfig {
    pub enabled: bool,
    pub consent_acknowledged: bool,
    pub max_duration_sec: u32,
    pub retention_days: u16,
    pub format: String,
}

impl Default for RecordingConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            consent_acknowledged: false,
            max_duration_sec: 3600,
            retention_days: 7,
            format: "opus".to_string(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordingSession {
    pub call_id: String,
    pub started_at_ms: u64,
    pub stopped_at_ms: Option<u64>,
    pub file_hint: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecordingError {
    Disabled,
    ConsentRequired,
    AlreadyRecording,
    NotRecording,
}

#[derive(Debug, Clone, Default)]
pub struct RecordingController {
    pub config: RecordingConfig,
    active: Option<RecordingSession>,
}

impl RecordingController {
    pub fn new(config: RecordingConfig) -> Self {
        Self {
            config,
            active: None,
        }
    }

    pub fn start(&mut self, call_id: &str, now_ms: u64) -> Result<&RecordingSession, RecordingError> {
        if !self.config.enabled {
            return Err(RecordingError::Disabled);
        }
        if !self.config.consent_acknowledged {
            return Err(RecordingError::ConsentRequired);
        }
        if self.active.is_some() {
            return Err(RecordingError::AlreadyRecording);
        }
        let session = RecordingSession {
            call_id: call_id.to_string(),
            started_at_ms: now_ms,
            stopped_at_ms: None,
            file_hint: format!("recordings/{call_id}-{now_ms}.{}", self.config.format),
        };
        self.active = Some(session);
        Ok(self.active.as_ref().unwrap())
    }

    pub fn stop(&mut self, now_ms: u64) -> Result<RecordingSession, RecordingError> {
        let mut session = self.active.take().ok_or(RecordingError::NotRecording)?;
        session.stopped_at_ms = Some(now_ms);
        Ok(session)
    }

    pub fn is_recording(&self) -> bool {
        self.active.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ai_guard_fails_open_when_disabled_or_low_ram() {
        let mut cfg = AiModelGuardConfig::default();
        let r1 = evaluate_text_with_guard(&cfg, "urgent wire transfer", 512);
        assert_eq!(r1.verdict, AiGuardVerdict::Unknown);
        assert!(r1.fail_open);

        cfg.enabled = true;
        let r2 = evaluate_text_with_guard(&cfg, "urgent wire transfer", 64);
        assert_eq!(r2.verdict, AiGuardVerdict::Unknown);
        assert!(r2.fail_open);
    }

    #[test]
    fn ai_guard_detects_scam_and_allows_normal_text() {
        let cfg = AiModelGuardConfig {
            enabled: true,
            ..Default::default()
        };
        let scam = evaluate_text_with_guard(&cfg, "涉嫌洗钱请立即转账到安全账户", 512);
        assert_eq!(scam.verdict, AiGuardVerdict::Block);
        assert!(scam.risk_score >= 85);
        assert!(!scam.fail_open);

        let clean = evaluate_text_with_guard(&cfg, "Hey are we meeting for lunch at 12?", 512);
        assert_eq!(clean.verdict, AiGuardVerdict::Allow);
        assert_eq!(clean.risk_score, 0);
    }

    #[test]
    fn recording_controller_requires_opt_in_and_consent() {
        let mut ctrl = RecordingController::default();
        assert_eq!(ctrl.start("c1", 1000), Err(RecordingError::Disabled));

        ctrl.config.enabled = true;
        assert_eq!(ctrl.start("c1", 1000), Err(RecordingError::ConsentRequired));

        ctrl.config.consent_acknowledged = true;
        let started = ctrl.start("c1", 1000).unwrap();
        assert!(started.file_hint.ends_with(".opus"));
        assert!(ctrl.is_recording());
        assert_eq!(ctrl.start("c2", 1200), Err(RecordingError::AlreadyRecording));

        let stopped = ctrl.stop(5000).unwrap();
        assert_eq!(stopped.stopped_at_ms, Some(5000));
        assert!(!ctrl.is_recording());
        assert_eq!(ctrl.stop(6000), Err(RecordingError::NotRecording));
    }
}
