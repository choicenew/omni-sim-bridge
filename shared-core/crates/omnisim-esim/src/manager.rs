//! Stateful eSIM profile manager backed by a mockable `LpacRunner` trait.

use crate::command::LpacCommand;
use crate::parser::{check_lpac_ok, parse_lpac_profiles, EsimError, EsimProfile};

/// Abstraction over executing the external `lpac` CLI binary.
pub trait LpacRunner {
    fn run(&mut self, command: &LpacCommand) -> Result<String, EsimError>;
}

/// Manages cached eSIM profiles and the currently active ICCID.
#[derive(Debug, Clone)]
pub struct EsimManager<R: LpacRunner> {
    runner: R,
    pub profiles: Vec<EsimProfile>,
    pub active_iccid: Option<String>,
}

impl<R: LpacRunner> EsimManager<R> {
    pub fn new(runner: R) -> Self {
        Self {
            runner,
            profiles: Vec::new(),
            active_iccid: None,
        }
    }

    /// Queries `lpac profile list` and refreshes `profiles` and `active_iccid`.
    pub fn refresh_profiles(&mut self) -> Result<&[EsimProfile], EsimError> {
        let json = self.runner.run(&LpacCommand::profile_list())?;
        let profiles = parse_lpac_profiles(&json)?;
        self.active_iccid = profiles
            .iter()
            .find(|p| p.enabled)
            .map(|p| p.iccid.clone());
        self.profiles = profiles;
        Ok(&self.profiles)
    }

    /// Enables the specified profile ICCID and updates local active state.
    pub fn enable_profile(&mut self, iccid: &str) -> Result<(), EsimError> {
        let cmd = LpacCommand::profile_enable(iccid)?;
        let resp = self.runner.run(&cmd)?;
        check_lpac_ok(&resp)?;

        let mut found = false;
        for p in &mut self.profiles {
            if p.iccid == iccid {
                p.enabled = true;
                found = true;
            } else {
                p.enabled = false;
            }
        }
        if !self.profiles.is_empty() && !found {
            return Err(EsimError::ProfileNotFound(iccid.to_string()));
        }
        self.active_iccid = Some(iccid.to_string());
        Ok(())
    }

    /// Disables the specified profile ICCID and clears `active_iccid` if it was active.
    pub fn disable_profile(&mut self, iccid: &str) -> Result<(), EsimError> {
        let cmd = LpacCommand::profile_disable(iccid)?;
        let resp = self.runner.run(&cmd)?;
        check_lpac_ok(&resp)?;

        for p in &mut self.profiles {
            if p.iccid == iccid {
                p.enabled = false;
            }
        }
        if self.active_iccid.as_deref() == Some(iccid) {
            self.active_iccid = None;
        }
        Ok(())
    }

    pub fn runner(&self) -> &R {
        &self.runner
    }
}
