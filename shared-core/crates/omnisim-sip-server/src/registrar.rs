//! Optional local SIP registrar and parallel-forking call state machine.

use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SipError {
    Disabled,
    InvalidInput(&'static str),
    NoRegisteredDevices(String),
    UnknownCall(String),
    WinnerNotRinging { call_id: String, device_id: String },
}

impl std::fmt::Display for SipError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SipError::Disabled => write!(f, "local SIP registrar is disabled"),
            SipError::InvalidInput(msg) => write!(f, "invalid SIP input: {msg}"),
            SipError::NoRegisteredDevices(aor) => {
                write!(f, "no registered devices for AOR {aor:?}")
            }
            SipError::UnknownCall(call_id) => write!(f, "unknown call_id {call_id:?}"),
            SipError::WinnerNotRinging { call_id, device_id } => {
                write!(f, "device {device_id:?} is not ringing on call {call_id:?}")
            }
        }
    }
}

impl std::error::Error for SipError {}

/// Single device binding stored under an AOR / `sim_slot` key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SipRegistration {
    pub aor: String,
    pub sim_slot: u8,
    pub device_id: String,
    pub contact_uri: String,
    pub expires_secs: u32,
    pub registered_at_ms: u64,
}

impl SipRegistration {
    pub fn expires_at_ms(&self) -> u64 {
        self.registered_at_ms
            .saturating_add((self.expires_secs as u64).saturating_mul(1_000))
    }

    pub fn is_expired(&self, now_ms: u64) -> bool {
        self.expires_secs == 0 || now_ms >= self.expires_at_ms()
    }
}

/// Outbound parallel ringing leg created when forking an incoming `INVITE`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RingingLeg {
    pub call_id: String,
    pub aor: String,
    pub from_uri: String,
    pub device_id: String,
    pub contact_uri: String,
    pub via_branch: String,
}

/// Target for an RFC 3261 `CANCEL` request sent after another leg answers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CancelTarget {
    pub call_id: String,
    pub device_id: String,
    pub contact_uri: String,
    pub via_branch: String,
}

/// Optional local SIP registrar supporting multi-device `REGISTER`, TTL expiry,
/// parallel incoming `INVITE` forking, and cancel-on-first-answer.
#[derive(Debug, Clone)]
pub struct LocalSipRegistrar {
    enabled: bool,
    branch_seq: u64,
    /// Map from AOR -> Vec<SipRegistration>
    registrations: HashMap<String, Vec<SipRegistration>>,
    /// Map from call_id -> active ringing legs
    active_calls: HashMap<String, Vec<RingingLeg>>,
}

impl LocalSipRegistrar {
    pub fn new(enabled: bool) -> Self {
        Self {
            enabled,
            branch_seq: 1,
            registrations: HashMap::new(),
            active_calls: HashMap::new(),
        }
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
        if !enabled {
            self.active_calls.clear();
        }
    }

    fn ensure_enabled(&self) -> Result<(), SipError> {
        if self.enabled {
            Ok(())
        } else {
            Err(SipError::Disabled)
        }
    }

    /// Registers or refreshes a device binding for `aor` / `sim_slot`.
    /// Passing `expires_secs == 0` deregisters that device.
    pub fn register(
        &mut self,
        aor: impl Into<String>,
        sim_slot: u8,
        device_id: impl Into<String>,
        contact_uri: impl Into<String>,
        expires_secs: u32,
        registered_at_ms: u64,
    ) -> Result<(), SipError> {
        self.ensure_enabled()?;
        let aor = aor.into().trim().to_string();
        let device_id = device_id.into().trim().to_string();
        let contact_uri = contact_uri.into().trim().to_string();
        if aor.is_empty() || device_id.is_empty() || contact_uri.is_empty() {
            return Err(SipError::InvalidInput(
                "aor, device_id, and contact_uri must be non-empty",
            ));
        }

        let list = self.registrations.entry(aor.clone()).or_default();
        list.retain(|r| r.device_id != device_id);
        if expires_secs > 0 {
            list.push(SipRegistration {
                aor,
                sim_slot,
                device_id,
                contact_uri,
                expires_secs,
                registered_at_ms,
            });
        } else if list.is_empty() {
            self.registrations.remove(&aor);
        }
        Ok(())
    }

    /// Returns all currently stored registrations for `aor`.
    pub fn registrations_for(&self, aor: &str) -> &[SipRegistration] {
        self.registrations
            .get(aor)
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }

    /// Removes all expired device bindings and returns the count pruned.
    pub fn prune_expired(&mut self, now_ms: u64) -> usize {
        let mut removed = 0usize;
        self.registrations.retain(|_, list| {
            let before = list.len();
            list.retain(|r| !r.is_expired(now_ms));
            removed += before - list.len();
            !list.is_empty()
        });
        removed
    }

    /// Forks an incoming `INVITE` into parallel ringing legs with unique RFC 3261
    /// `z9hG4bK-...` Via branch identifiers for every device registered under `aor`.
    pub fn fork_incoming_invite(
        &mut self,
        aor: &str,
        call_id: &str,
        from_uri: &str,
    ) -> Result<Vec<RingingLeg>, SipError> {
        self.ensure_enabled()?;
        if aor.trim().is_empty() || call_id.trim().is_empty() || from_uri.trim().is_empty() {
            return Err(SipError::InvalidInput(
                "aor, call_id, and from_uri must be non-empty",
            ));
        }
        let regs = self
            .registrations
            .get(aor)
            .filter(|v| !v.is_empty())
            .ok_or_else(|| SipError::NoRegisteredDevices(aor.to_string()))?;

        let mut legs = Vec::with_capacity(regs.len());
        for reg in regs {
            let branch = format!("z9hG4bK-omnisim-{:08x}", self.branch_seq);
            self.branch_seq += 1;
            legs.push(RingingLeg {
                call_id: call_id.to_string(),
                aor: aor.to_string(),
                from_uri: from_uri.to_string(),
                device_id: reg.device_id.clone(),
                contact_uri: reg.contact_uri.clone(),
                via_branch: branch,
            });
        }

        self.active_calls.insert(call_id.to_string(), legs.clone());
        Ok(legs)
    }

    /// Records that `winning_device_id` answered `call_id` and returns `CANCEL`
    /// targets for every other ringing leg of that call.
    pub fn winner_answered(
        &mut self,
        call_id: &str,
        winning_device_id: &str,
    ) -> Result<Vec<CancelTarget>, SipError> {
        self.ensure_enabled()?;
        let legs = self
            .active_calls
            .get(call_id)
            .ok_or_else(|| SipError::UnknownCall(call_id.to_string()))?;

        if !legs.iter().any(|l| l.device_id == winning_device_id) {
            return Err(SipError::WinnerNotRinging {
                call_id: call_id.to_string(),
                device_id: winning_device_id.to_string(),
            });
        }

        let legs = self.active_calls.remove(call_id).unwrap_or_default();
        let cancels = legs
            .into_iter()
            .filter(|l| l.device_id != winning_device_id)
            .map(|l| CancelTarget {
                call_id: l.call_id,
                device_id: l.device_id,
                contact_uri: l.contact_uri,
                via_branch: l.via_branch,
            })
            .collect();
        Ok(cancels)
    }
}
