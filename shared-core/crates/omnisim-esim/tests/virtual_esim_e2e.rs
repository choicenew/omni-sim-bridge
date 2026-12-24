// OmniSIM Bridge Source-Available Noncommercial License
// Copyright (c) 2026 choicenew. All rights reserved.
// See LICENSE in the repository root for full terms.

//! Virtual multi-eUICC eSIM simulation test.
//!
//! Exercises `EsimManager` + `EsimPool` + `LpacCommand` + `parse_lpac_profiles`
//! end-to-end with a simulated `lpac` backend across multiple eUICC chips
//! without requiring physical eSIM hardware.

use std::collections::BTreeMap;

use omnisim_esim::{
    EsimManager, EsimPool, EsimQuery, EuiccChip, LpacCommand, LpacRunner, ProfileMeta,
};

struct VirtualLpac {
    profiles: BTreeMap<String, (String, String, bool)>, // iccid -> (nick, provider, enabled)
    last_args: Vec<Vec<String>>,
}

impl VirtualLpac {
    fn new() -> Self {
        let mut profiles = BTreeMap::new();
        profiles.insert(
            "89012600000000000001".to_string(),
            ("US-Primary".to_string(), "T-Mobile".to_string(), true),
        );
        profiles.insert(
            "89012600000000000002".to_string(),
            ("UK-OTP".to_string(), "Vodafone".to_string(), false),
        );
        profiles.insert(
            "89012600000000000003".to_string(),
            ("JP-Travel".to_string(), "IIJmio".to_string(), false),
        );
        Self {
            profiles,
            last_args: Vec::new(),
        }
    }

    fn profiles_json(&self) -> String {
        let items: Vec<String> = self
            .profiles
            .iter()
            .map(|(iccid, (nick, provider, enabled))| {
                let state = if *enabled { "enabled" } else { "disabled" };
                format!(
                    r#"{{"iccid":"{iccid}","profileNickname":"{nick}","serviceProviderName":"{provider}","profileState":"{state}"}}"#
                )
            })
            .collect();
        format!(
            r#"{{"type":"lpa","payload":{{"code":0,"message":"success","data":[{}]}}}}"#,
            items.join(",")
        )
    }
}

impl LpacRunner for VirtualLpac {
    fn run(&mut self, command: &LpacCommand) -> Result<String, omnisim_esim::EsimError> {
        let args = command.to_args();
        self.last_args.push(args.clone());
        match args.as_slice() {
            [a, b] if a == "profile" && b == "list" => Ok(self.profiles_json()),
            [a, b, iccid] if a == "profile" && b == "enable" => {
                if !self.profiles.contains_key(iccid) {
                    return Ok(
                        r#"{"type":"lpa","payload":{"code":404,"message":"not found","data":null}}"#
                            .to_string(),
                    );
                }
                for (k, v) in self.profiles.iter_mut() {
                    v.2 = k == iccid;
                }
                Ok(r#"{"type":"lpa","payload":{"code":0,"message":"success","data":null}}"#
                    .to_string())
            }
            [a, b, iccid] if a == "profile" && b == "disable" => {
                if let Some(entry) = self.profiles.get_mut(iccid) {
                    entry.2 = false;
                }
                Ok(r#"{"type":"lpa","payload":{"code":0,"message":"success","data":null}}"#
                    .to_string())
            }
            _ => Ok(
                r#"{"type":"lpa","payload":{"code":0,"message":"success","data":null}}"#
                    .to_string(),
            ),
        }
    }
}

#[test]
fn virtual_esim_manager_and_multi_chip_pool_switch_and_search() {
    let mut mgr = EsimManager::new(VirtualLpac::new());
    let list = mgr.refresh_profiles().unwrap().to_vec();
    assert_eq!(list.len(), 3);
    assert_eq!(mgr.active_iccid.as_deref(), Some("89012600000000000001"));

    // Switch active profile via simulated `lpac profile enable`.
    mgr.enable_profile("89012600000000000002").unwrap();
    assert_eq!(mgr.active_iccid.as_deref(), Some("89012600000000000002"));

    // Re-query from virtual backend to confirm persisted state matches.
    let after = mgr.refresh_profiles().unwrap().to_vec();
    let enabled: Vec<&str> = after
        .iter()
        .filter(|p| p.enabled)
        .map(|p| p.iccid.as_str())
        .collect();
    assert_eq!(enabled, vec!["89012600000000000002"]);

    // Load into multi-eUICC pool alongside a second independent chip.
    let mut pool = EsimPool::new();
    let mut chip_a = EuiccChip::new("8904900000000000000000000000000A", "Phone ESTK", "slot-0");
    chip_a.profiles = after;
    pool.upsert_chip(chip_a);

    let mut chip_b = EuiccChip::new("8904900000000000000000000000000B", "USB Reader", "usb-0");
    chip_b.profiles.push(omnisim_esim::EsimProfile {
        iccid: "89019990000000000001".to_string(),
        isdp_aid: None,
        nickname: Some("HK-Backup".to_string()),
        provider: Some("CSL".to_string()),
        enabled: true,
    });
    pool.upsert_chip(chip_b);

    pool.set_meta(
        "89012600000000000002",
        ProfileMeta {
            tags: vec!["otp".to_string(), "bank".to_string()],
            region: Some("UK".to_string()),
            favorite: true,
            last_used_ms: Some(1_000),
        },
    );

    // Disable on chip A must NOT touch chip B's active profile.
    pool.switch_active(
        "8904900000000000000000000000000A",
        "89012600000000000003",
        2_000,
    )
    .unwrap();
    assert_eq!(
        pool.chip("8904900000000000000000000000000B")
            .unwrap()
            .active_iccid
            .as_deref(),
        Some("89019990000000000001")
    );

    let otp_hits = pool.query(&EsimQuery {
        tag: Some("otp".to_string()),
        ..Default::default()
    });
    assert_eq!(otp_hits.total, 1);
    assert_eq!(otp_hits.items[0].profile.iccid, "89012600000000000002");

    // Disable profile cleanly.
    mgr.disable_profile("89012600000000000002").unwrap();
    assert_eq!(mgr.active_iccid, None);
}
