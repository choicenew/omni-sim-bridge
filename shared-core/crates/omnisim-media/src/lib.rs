//! Real `xphone` 0.6.0 (MIT) SIP/RTP telephony integration wrappers for OmniSIM Bridge.
//!
//! Maps OmniSIM SIP trunk credentials and [`AudioCodec`] preferences into
//! [`xphone::Config`] and constructs real [`xphone::Phone`] instances.

use std::time::Duration;

use omnisim_core::protocol::AudioCodec;
pub use xphone;
pub use xphone::{Codec, Config, DtmfMode, Phone, PhoneBuilder, PhoneState};

/// OmniSIM SIP trunk parameters mapped onto an [`xphone::Config`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OmniSipTrunkParams {
    pub username: String,
    pub password: String,
    pub host: String,
    pub port: u16,
    pub transport: String,
    pub codecs: Vec<Codec>,
    pub register_expiry_secs: u64,
    pub srtp: bool,
    pub nat: bool,
    pub stun_server: Option<String>,
    pub user_agent: String,
}

impl OmniSipTrunkParams {
    pub fn new(
        username: impl Into<String>,
        password: impl Into<String>,
        host: impl Into<String>,
    ) -> Self {
        Self {
            username: username.into(),
            password: password.into(),
            host: host.into(),
            port: 5060,
            transport: "udp".to_string(),
            codecs: default_codec_prefs(),
            register_expiry_secs: 300,
            srtp: false,
            nat: true,
            stun_server: None,
            user_agent: "OmniSIM-Bridge/0.1".to_string(),
        }
    }
}

/// Default OmniSIM codec priority list for `xphone`.
pub fn default_codec_prefs() -> Vec<Codec> {
    vec![Codec::PCMU, Codec::PCMA, Codec::Opus, Codec::TelephoneEvent]
}

/// Maps an [`omnisim_core::protocol::AudioCodec`] to the corresponding [`xphone::Codec`].
pub fn map_audio_codec(codec: AudioCodec) -> Codec {
    match codec {
        AudioCodec::Opus16k => Codec::Opus,
        AudioCodec::Pcm16_16k => Codec::G722,
        AudioCodec::Pcmu8k => Codec::PCMU,
    }
}

/// Builds a real [`xphone::Config`] from [`OmniSipTrunkParams`].
pub fn build_xphone_config(params: &OmniSipTrunkParams) -> Config {
    let codecs = if params.codecs.is_empty() {
        default_codec_prefs()
    } else {
        params.codecs.clone()
    };

    let mut builder = PhoneBuilder::new()
        .credentials(&params.username, &params.password, &params.host)
        .port(params.port)
        .transport(&params.transport)
        .codecs(codecs)
        .register_expiry(Duration::from_secs(params.register_expiry_secs))
        .srtp(params.srtp)
        .with_nat(params.nat)
        .dtmf_mode(DtmfMode::Rfc4733)
        .user_agent(&params.user_agent);

    if let Some(ref stun) = params.stun_server {
        builder = builder.stun_server(stun);
    }

    builder.build()
}

/// Builds a real [`xphone::Phone`] from [`OmniSipTrunkParams`].
pub fn build_xphone_phone(params: &OmniSipTrunkParams) -> Phone {
    Phone::new(build_xphone_config(params))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_omnisim_audio_codecs_to_xphone_codecs() {
        assert_eq!(map_audio_codec(AudioCodec::Pcmu8k), Codec::PCMU);
        assert_eq!(map_audio_codec(AudioCodec::Opus16k), Codec::Opus);
        assert_eq!(map_audio_codec(AudioCodec::Pcm16_16k), Codec::G722);

        assert_eq!(Codec::PCMU.payload_type(), 0);
        assert_eq!(Codec::PCMA.payload_type(), 8);
        assert_eq!(Codec::TelephoneEvent.payload_type(), 101);
        assert_eq!(Codec::Opus.payload_type(), 111);
    }

    #[test]
    fn builds_real_xphone_config_from_trunk_params() {
        let mut params = OmniSipTrunkParams::new("sim-slot-0", "s3cr3t", "pbx.home.local");
        params.port = 5061;
        params.transport = "tcp".to_string();
        params.srtp = true;
        params.stun_server = Some("stun.l.google.com:19302".to_string());
        params.codecs = vec![
            map_audio_codec(AudioCodec::Opus16k),
            Codec::PCMU,
            Codec::PCMA,
            Codec::TelephoneEvent,
        ];

        let cfg = build_xphone_config(&params);
        assert_eq!(cfg.username, "sim-slot-0");
        assert_eq!(cfg.password, "s3cr3t");
        assert_eq!(cfg.host, "pbx.home.local");
        assert_eq!(cfg.port, 5061);
        assert_eq!(cfg.transport, "tcp");
        assert!(cfg.srtp);
        assert!(cfg.nat);
        assert_eq!(cfg.stun_server.as_deref(), Some("stun.l.google.com:19302"));
        assert_eq!(cfg.register_expiry, Duration::from_secs(300));
        assert_eq!(cfg.user_agent, "OmniSIM-Bridge/0.1");
        assert_eq!(
            cfg.codec_prefs,
            vec![Codec::Opus, Codec::PCMU, Codec::PCMA, Codec::TelephoneEvent]
        );
    }

    #[test]
    fn builds_real_xphone_phone_starting_disconnected() {
        let params = OmniSipTrunkParams::new("1001", "pass", "127.0.0.1");
        let phone = build_xphone_phone(&params);
        assert_eq!(phone.state(), PhoneState::Disconnected);
    }
}
