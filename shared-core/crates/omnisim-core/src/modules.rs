// OmniSIM Bridge Source-Available Noncommercial License
// Copyright (c) 2026 choicenew. All rights reserved.
// See LICENSE in the repository root for full terms.

//! Optional loadable module registry so extended features (clipboard, notifications,
//! file drop, eSIM, VPN, VoWiFi, hotspot sync) can be independently toggled without
//! affecting core pairing, calls, or SMS.

use std::collections::BTreeSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum OptionalModule {
    Notify,
    Clipboard,
    FileDrop,
    Esim,
    Vpn,
    VoWifi,
    HotspotSync,
    SpamFilter,
    CallRecording,
    OnDeviceAi,
}

impl OptionalModule {
    pub fn as_wire(self) -> &'static str {
        match self {
            OptionalModule::Notify => "notify",
            OptionalModule::Clipboard => "clipboard",
            OptionalModule::FileDrop => "file_drop",
            OptionalModule::Esim => "esim",
            OptionalModule::Vpn => "vpn",
            OptionalModule::VoWifi => "vowifi",
            OptionalModule::HotspotSync => "hotspot_sync",
            OptionalModule::SpamFilter => "spam_filter",
            OptionalModule::CallRecording => "call_recording",
            OptionalModule::OnDeviceAi => "on_device_ai",
        }
    }

    pub fn from_wire(value: &str) -> Option<Self> {
        match value.trim() {
            "notify" => Some(OptionalModule::Notify),
            "clipboard" => Some(OptionalModule::Clipboard),
            "file_drop" => Some(OptionalModule::FileDrop),
            "esim" => Some(OptionalModule::Esim),
            "vpn" => Some(OptionalModule::Vpn),
            "vowifi" => Some(OptionalModule::VoWifi),
            "hotspot_sync" => Some(OptionalModule::HotspotSync),
            "spam_filter" => Some(OptionalModule::SpamFilter),
            "call_recording" => Some(OptionalModule::CallRecording),
            "on_device_ai" => Some(OptionalModule::OnDeviceAi),
            _ => None,
        }
    }

    pub const ALL: [OptionalModule; 10] = [
        OptionalModule::Notify,
        OptionalModule::Clipboard,
        OptionalModule::FileDrop,
        OptionalModule::Esim,
        OptionalModule::Vpn,
        OptionalModule::VoWifi,
        OptionalModule::HotspotSync,
        OptionalModule::SpamFilter,
        OptionalModule::CallRecording,
        OptionalModule::OnDeviceAi,
    ];
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModuleConfig {
    enabled: BTreeSet<OptionalModule>,
}

impl Default for ModuleConfig {
    fn default() -> Self {
        let mut enabled = BTreeSet::new();
        enabled.insert(OptionalModule::Notify);
        enabled.insert(OptionalModule::Esim);
        enabled.insert(OptionalModule::Vpn);
        enabled.insert(OptionalModule::HotspotSync);
        Self { enabled }
    }
}

impl ModuleConfig {
    pub fn empty() -> Self {
        Self {
            enabled: BTreeSet::new(),
        }
    }

    pub fn is_enabled(&self, module: OptionalModule) -> bool {
        self.enabled.contains(&module)
    }

    pub fn set_enabled(&mut self, module: OptionalModule, on: bool) {
        if on {
            self.enabled.insert(module);
        } else {
            self.enabled.remove(&module);
        }
    }

    pub fn enabled_wire_names(&self) -> Vec<&'static str> {
        self.enabled.iter().map(|m| m.as_wire()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn module_wire_round_trip() {
        for m in OptionalModule::ALL {
            assert_eq!(OptionalModule::from_wire(m.as_wire()), Some(m));
        }
        assert_eq!(OptionalModule::from_wire("unknown"), None);
    }

    #[test]
    fn module_config_toggles_independently() {
        let mut cfg = ModuleConfig::default();
        assert!(cfg.is_enabled(OptionalModule::Notify));
        assert!(!cfg.is_enabled(OptionalModule::Clipboard));
        assert!(!cfg.is_enabled(OptionalModule::FileDrop));

        cfg.set_enabled(OptionalModule::Clipboard, true);
        cfg.set_enabled(OptionalModule::Notify, false);
        assert!(cfg.is_enabled(OptionalModule::Clipboard));
        assert!(!cfg.is_enabled(OptionalModule::Notify));
        assert!(cfg.enabled_wire_names().contains(&"clipboard"));
    }
}
