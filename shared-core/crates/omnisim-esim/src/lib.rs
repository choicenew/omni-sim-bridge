//! Zero-dependency `estkme-group/lpac` CLI command builder, JSON output parser,
//! and stateful `EsimManager` for OmniSIM Bridge.

pub mod command;
pub mod manager;
pub mod parser;
pub mod pool;
pub mod runner;

pub use command::LpacCommand;
pub use manager::{EsimManager, LpacRunner};
pub use parser::{check_lpac_ok, parse_lpac_profiles, EsimError, EsimProfile};
pub use pool::{EsimPage, EsimPool, EsimQuery, EuiccChip, PoolEntry, ProfileMeta};
pub use runner::SystemLpacRunner;

#[cfg(test)]
mod tests {
    use super::*;

    struct MockLpac {
        commands: Vec<Vec<String>>,
        next_response: Result<String, EsimError>,
    }

    impl MockLpac {
        fn ok(json: &str) -> Self {
            Self {
                commands: Vec::new(),
                next_response: Ok(json.to_string()),
            }
        }
    }

    impl LpacRunner for MockLpac {
        fn run(&mut self, command: &LpacCommand) -> Result<String, EsimError> {
            self.commands.push(command.to_args());
            self.next_response.clone()
        }
    }

    #[test]
    fn command_builder_generates_expected_args() {
        assert_eq!(LpacCommand::chip_info().to_args(), vec!["chip", "info"]);
        assert_eq!(
            LpacCommand::profile_list().to_args(),
            vec!["profile", "list"]
        );
        assert_eq!(
            LpacCommand::profile_enable("8901260000000000001F")
                .unwrap()
                .to_args(),
            vec!["profile", "enable", "8901260000000000001F"]
        );
        assert_eq!(
            LpacCommand::profile_disable("8901260000000000001F")
                .unwrap()
                .to_args(),
            vec!["profile", "disable", "8901260000000000001F"]
        );
        assert_eq!(
            LpacCommand::profile_delete("8901260000000000001F")
                .unwrap()
                .to_args(),
            vec!["profile", "delete", "8901260000000000001F"]
        );
        assert_eq!(
            LpacCommand::profile_nickname("8901260000000000001F", "Travel")
                .unwrap()
                .to_args(),
            vec!["profile", "nickname", "8901260000000000001F", "Travel"]
        );
        assert_eq!(
            LpacCommand::profile_download("smdp.example.com", "MATCH-123", None)
                .unwrap()
                .to_args(),
            vec![
                "profile",
                "download",
                "-s",
                "smdp.example.com",
                "-m",
                "MATCH-123"
            ]
        );
        assert!(LpacCommand::profile_enable("bad").is_err());
    }

    #[test]
    fn parse_lpac_profiles_success_and_error_codes() {
        let ok_json = r#"{
            "type": "lpa",
            "payload": {
                "code": 0,
                "message": "success",
                "data": [
                    {
                        "iccid": "8901260000000000001F",
                        "isdpAid": "A0000005591010FFFFFFFF8900000100",
                        "state": "enabled",
                        "profileNickname": "Primary US",
                        "serviceProviderName": "T-Mobile"
                    },
                    {
                        "iccid": "8944100000000000002F",
                        "state": "disabled",
                        "profileName": "UK Roaming",
                        "serviceProviderName": "Vodafone"
                    }
                ]
            }
        }"#;
        let profiles = parse_lpac_profiles(ok_json).unwrap();
        assert_eq!(profiles.len(), 2);
        assert!(profiles[0].enabled);
        assert_eq!(profiles[0].nickname.as_deref(), Some("Primary US"));
        assert!(!profiles[1].enabled);
        assert_eq!(profiles[1].provider.as_deref(), Some("Vodafone"));

        let err_json = r#"{"type":"lpa","payload":{"code":-1,"message":"no eUICC detected","data":null}}"#;
        assert_eq!(
            parse_lpac_profiles(err_json).unwrap_err(),
            EsimError::LpacError {
                code: -1,
                message: "no eUICC detected".to_string()
            }
        );
    }

    #[test]
    fn manager_refresh_enable_and_disable_switching() {
        let list_json = r#"{
            "type": "lpa",
            "payload": {
                "code": 0,
                "data": [
                    {"iccid": "8901260000000000001F", "state": "enabled", "profileNickname": "US"},
                    {"iccid": "8944100000000000002F", "state": "disabled", "profileNickname": "UK"}
                ]
            }
        }"#;
        let mut mgr = EsimManager::new(MockLpac::ok(list_json));
        mgr.refresh_profiles().unwrap();
        assert_eq!(mgr.active_iccid.as_deref(), Some("8901260000000000001F"));

        // Switch active profile to UK.
        mgr.enable_profile("8944100000000000002F").unwrap();
        assert_eq!(mgr.active_iccid.as_deref(), Some("8944100000000000002F"));
        assert!(!mgr.profiles[0].enabled);
        assert!(mgr.profiles[1].enabled);

        // Disable UK -> no active profile.
        mgr.disable_profile("8944100000000000002F").unwrap();
        assert_eq!(mgr.active_iccid, None);
        assert!(!mgr.profiles[1].enabled);
    }
}
