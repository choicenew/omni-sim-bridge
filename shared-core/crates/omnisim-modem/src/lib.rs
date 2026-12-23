//! Zero-dependency AT command builders/parsers, multi-line SIM/eSIM models,
//! `lpac` JSON parser, and VoWiFi / SIP trunk configuration models.

pub mod at;
pub mod config;
pub mod error;
pub mod runner;
pub mod sim;

pub use at::{
    cmd_atd, cmd_cimi, cmd_cmgf_text, cmd_cnum, cmd_creg_query, cmd_csq, cmd_dial, cmd_hangup,
    is_ok_response, parse_cimi, parse_cnum, parse_creg, parse_csq, NetworkRegistration,
    RegistrationStatus, SignalQuality, SubscriberNumber,
};
pub use config::{SipTransport, SipTrunkConfig, VoWifiConfig};
pub use error::ModemError;
pub use runner::SystemModemRunner;
pub use sim::{parse_lpac_profiles, EsimProfile, LineId, SimSlotInfo};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn at_command_builders() {
        assert_eq!(cmd_csq(), "AT+CSQ");
        assert_eq!(cmd_creg_query(), "AT+CREG?");
        assert_eq!(cmd_cimi(), "AT+CIMI");
        assert_eq!(cmd_cmgf_text(), "AT+CMGF=1");
        assert_eq!(cmd_hangup(), "ATH");
        assert_eq!(cmd_cnum(), "AT+CNUM");
        assert_eq!(cmd_dial("+15551234567").unwrap(), "ATD+15551234567;");
        assert_eq!(cmd_atd("+15551234567").unwrap(), "AT+ATD+15551234567;");
        assert!(cmd_atd("123;DROP").is_err());
        assert!(cmd_dial("").is_err());
    }

    #[test]
    fn csq_parsing_and_dbm_conversion() {
        let q = parse_csq("+CSQ: 20,99\r\n\r\nOK\r\n").unwrap();
        assert_eq!(q.rssi, 20);
        assert_eq!(q.ber, 99);
        assert_eq!(q.rssi_dbm(), Some(-73));

        let min = parse_csq("+CSQ: 0,0").unwrap();
        assert_eq!(min.rssi_dbm(), Some(-113));

        let max = parse_csq("+CSQ: 31,7").unwrap();
        assert_eq!(max.rssi_dbm(), Some(-51));

        let unknown = parse_csq("+CSQ: 99,99").unwrap();
        assert_eq!(unknown.rssi_dbm(), None);

        assert!(parse_csq("+CSQ: 50,0").is_err());
    }

    #[test]
    fn creg_cimi_cnum_parsing() {
        let reg = parse_creg("+CREG: 2,5,\"1A2B\",\"004F3C\"\r\nOK").unwrap();
        assert_eq!(reg.stat_n, 2);
        assert_eq!(reg.status, RegistrationStatus::RegisteredRoaming);
        assert!(reg.status.is_registered());
        assert_eq!(reg.lac.as_deref(), Some("1A2B"));
        assert_eq!(reg.ci.as_deref(), Some("004F3C"));

        let imsi = parse_cimi("AT+CIMI\r\n310260123456789\r\n\r\nOK\r\n").unwrap();
        assert_eq!(imsi, "310260123456789");

        let nums = parse_cnum("+CNUM: \"Main, Line\",\"+15559876543\",145\r\nOK").unwrap();
        assert_eq!(nums.len(), 1);
        assert_eq!(nums[0].alpha.as_deref(), Some("Main, Line"));
        assert_eq!(nums[0].number, "+15559876543");
        assert_eq!(nums[0].num_type, Some(145));
        assert!(is_ok_response("+CNUM:\r\nOK\r\n"));
    }

    #[test]
    fn lpac_esim_profile_list_parsing() {
        let sample = r#"{
            "type": "lpa",
            "payload": {
                "code": 0,
                "message": "success",
                "data": [
                    {
                        "iccid": "8901260000000000001F",
                        "state": "enabled",
                        "profileNickname": "Travel US",
                        "serviceProviderName": "T-Mobile",
                        "isdpAid": "A0000005591010FFFFFFFF8900000100"
                    },
                    {
                        "iccid": "8944100000000000002F",
                        "state": "disabled",
                        "profileName": "UK Backup",
                        "serviceProviderName": "Vodafone"
                    }
                ]
            }
        }"#;

        let profiles = parse_lpac_profiles(sample).unwrap();
        assert_eq!(profiles.len(), 2);
        assert_eq!(profiles[0].iccid, "8901260000000000001F");
        assert!(profiles[0].enabled);
        assert_eq!(profiles[0].nickname.as_deref(), Some("Travel US"));
        assert_eq!(profiles[0].provider.as_deref(), Some("T-Mobile"));

        assert_eq!(profiles[1].iccid, "8944100000000000002F");
        assert!(!profiles[1].enabled);
        assert_eq!(profiles[1].nickname.as_deref(), Some("UK Backup"));

        let err_json = r#"{"type":"lpa","payload":{"code":-1,"message":"card not found","data":null}}"#;
        assert_eq!(
            parse_lpac_profiles(err_json).unwrap_err(),
            ModemError::LpacError {
                code: -1,
                message: "card not found".to_string()
            }
        );
    }

    #[test]
    fn vowifi_and_sip_trunk_config_validation() {
        let vowifi = VoWifiConfig {
            enabled: true,
            epdg_fqdn: "epdg.epc.mnc260.mcc310.pub.3gppnetwork.org".to_string(),
            imsi: "310260123456789".to_string(),
            mcc: "310".to_string(),
            mnc: "260".to_string(),
            prefer_wifi: true,
            ike_version: 2,
        };
        assert!(vowifi.validate().is_ok());

        let sip = SipTrunkConfig {
            enabled: true,
            host: "pbx.local".to_string(),
            port: 5061,
            username: "sim-slot-0".to_string(),
            password: "secret".to_string(),
            realm: Some("pbx.local".to_string()),
            transport: SipTransport::Tls,
            register_expires_s: 300,
        };
        assert!(sip.validate().is_ok());
        assert_eq!(sip.transport.as_str(), "tls");
    }
}
