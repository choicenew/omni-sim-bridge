//! OmniSIM Bridge Source-Available Noncommercial License.
//! Copyright (c) 2026 choicenew. All rights reserved.
//!
//! Hard SIM-slot authorization guard and number binding preventing silent
//! fallback to another SIM on outbound calls or SMS.

use std::collections::BTreeMap;
use std::fmt;

/// Runtime descriptor for a single physical or eSIM slot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SimLine {
    pub sim_slot: u8,
    pub phone_number: Option<String>,
    pub iccid: Option<String>,
    pub active: bool,
    pub registered: bool,
    pub ims_registered: bool,
    pub wifi_calling: bool,
    pub signal_dbm: Option<i32>,
    pub rat: String,
}

impl SimLine {
    pub fn new(sim_slot: u8) -> Self {
        Self {
            sim_slot,
            phone_number: None,
            iccid: None,
            active: false,
            registered: false,
            ims_registered: false,
            wifi_calling: false,
            signal_dbm: None,
            rat: "unknown".to_string(),
        }
    }
}

/// Hard-blocking errors returned by [`SimGuard`] when an outbound request
/// cannot be safely placed on the requested slot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SimGuardError {
    UnknownSlot(u8),
    InactiveSlot(u8),
    UnregisteredSlot(u8),
    NumberMismatch,
}

impl fmt::Display for SimGuardError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SimGuardError::UnknownSlot(slot) => write!(f, "unknown SIM slot {slot}"),
            SimGuardError::InactiveSlot(slot) => {
                write!(f, "SIM slot {slot} is inactive; silent fallback is blocked")
            }
            SimGuardError::UnregisteredSlot(slot) => {
                write!(f, "SIM slot {slot} is not registered; silent fallback is blocked")
            }
            SimGuardError::NumberMismatch => {
                write!(f, "SIM slot phone number does not match expected number")
            }
        }
    }
}

impl std::error::Error for SimGuardError {}

fn normalize_number(value: &str) -> String {
    value
        .chars()
        .filter(|c| c.is_ascii_digit() || *c == '+')
        .collect()
}

/// Registry of SIM lines that hard-blocks inactive/unregistered slots and
/// prevents silent fallback to a different SIM slot (avoiding surprise charges).
#[derive(Debug, Clone, Default)]
pub struct SimGuard {
    lines: BTreeMap<u8, SimLine>,
}

impl SimGuard {
    pub fn new() -> Self {
        Self::default()
    }

    /// Inserts or replaces the state for `line.sim_slot`.
    pub fn upsert(&mut self, line: SimLine) {
        self.lines.insert(line.sim_slot, line);
    }

    /// Returns the stored `SimLine` for `sim_slot`, if known.
    pub fn get(&self, sim_slot: u8) -> Option<&SimLine> {
        self.lines.get(&sim_slot)
    }

    /// Binds a verified phone number to an existing SIM slot.
    pub fn bind_number(
        &mut self,
        sim_slot: u8,
        phone_number: String,
    ) -> Result<(), SimGuardError> {
        let line = self
            .lines
            .get_mut(&sim_slot)
            .ok_or(SimGuardError::UnknownSlot(sim_slot))?;
        let trimmed = phone_number.trim();
        if trimmed.is_empty() {
            line.phone_number = None;
        } else {
            line.phone_number = Some(trimmed.to_string());
        }
        Ok(())
    }

    /// Returns the bound phone number recorded for events emitted on `sim_slot`.
    pub fn record_event_number(&self, sim_slot: u8) -> Option<String> {
        self.lines
            .get(&sim_slot)
            .and_then(|line| line.phone_number.clone())
    }

    /// Authorizes an outbound call or SMS strictly on `sim_slot`.
    ///
    /// Never falls back to another slot: if `sim_slot` is unknown, inactive,
    /// unregistered, or bound to a different phone number than `expected_number`,
    /// an error is returned immediately.
    pub fn authorize_outbound(
        &self,
        sim_slot: u8,
        expected_number: Option<&str>,
    ) -> Result<&SimLine, SimGuardError> {
        let line = self
            .lines
            .get(&sim_slot)
            .ok_or(SimGuardError::UnknownSlot(sim_slot))?;

        if !line.active {
            return Err(SimGuardError::InactiveSlot(sim_slot));
        }
        if !line.registered {
            return Err(SimGuardError::UnregisteredSlot(sim_slot));
        }

        if let Some(expected) = expected_number {
            let expected_norm = normalize_number(expected);
            let actual_norm = line
                .phone_number
                .as_deref()
                .map(normalize_number)
                .unwrap_or_default();
            if expected_norm.is_empty() || actual_norm != expected_norm {
                return Err(SimGuardError::NumberMismatch);
            }
        }

        Ok(line)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ready_line(slot: u8, number: Option<&str>) -> SimLine {
        SimLine {
            sim_slot: slot,
            phone_number: number.map(str::to_string),
            iccid: Some(format!("890126000000000000{slot}F")),
            active: true,
            registered: true,
            ims_registered: true,
            wifi_calling: false,
            signal_dbm: Some(-85),
            rat: "LTE".to_string(),
        }
    }

    #[test]
    fn blocks_inactive_and_unregistered_slots_without_fallback() {
        let mut guard = SimGuard::new();
        // Slot 0 is healthy and registered; slot 1 is inactive; slot 2 is active but unregistered.
        guard.upsert(ready_line(0, Some("+15550000001")));

        let mut inactive = ready_line(1, Some("+15550000002"));
        inactive.active = false;
        guard.upsert(inactive);

        let mut unregistered = ready_line(2, Some("+15550000003"));
        unregistered.registered = false;
        guard.upsert(unregistered);

        assert_eq!(
            guard.authorize_outbound(0, Some("+1 555-000-0001")).unwrap().sim_slot,
            0
        );
        assert_eq!(
            guard.authorize_outbound(1, None),
            Err(SimGuardError::InactiveSlot(1))
        );
        assert_eq!(
            guard.authorize_outbound(2, None),
            Err(SimGuardError::UnregisteredSlot(2))
        );
        assert_eq!(
            guard.authorize_outbound(3, None),
            Err(SimGuardError::UnknownSlot(3))
        );
    }

    #[test]
    fn binds_number_and_enforces_exact_match() {
        let mut guard = SimGuard::new();
        guard.upsert(ready_line(0, None));
        assert_eq!(guard.record_event_number(0), None);
        assert_eq!(
            guard.authorize_outbound(0, Some("+15551112222")),
            Err(SimGuardError::NumberMismatch)
        );

        guard.bind_number(0, "+15551112222".to_string()).unwrap();
        assert_eq!(
            guard.record_event_number(0).as_deref(),
            Some("+15551112222")
        );
        assert!(guard.authorize_outbound(0, Some("+15551112222")).is_ok());
        assert_eq!(
            guard.authorize_outbound(0, Some("+15559998888")),
            Err(SimGuardError::NumberMismatch)
        );
        assert_eq!(
            guard.bind_number(9, "+1".to_string()),
            Err(SimGuardError::UnknownSlot(9))
        );
    }
}
