//! Subprocess runner for external `mmcli` / `qmicli` modem management binaries.

use std::process::Command;

use crate::error::ModemError;

/// Executes external `mmcli` or `qmicli` commands via `std::process::Command`.
#[derive(Debug, Clone)]
pub struct SystemModemRunner {
    pub binary: String,
}

impl SystemModemRunner {
    pub fn new(binary: impl Into<String>) -> Self {
        Self {
            binary: binary.into(),
        }
    }

    /// Defaults to `"mmcli"` on `PATH`.
    pub fn mmcli() -> Self {
        Self::new("mmcli")
    }

    /// Defaults to `"qmicli"` on `PATH`.
    pub fn qmicli() -> Self {
        Self::new("qmicli")
    }

    /// Runs the configured binary with `args`, returning stdout on exit code 0.
    pub fn run(&self, args: &[&str]) -> Result<String, ModemError> {
        let output = Command::new(&self.binary)
            .args(args)
            .output()
            .map_err(|e| {
                ModemError::InvalidInput(format!("failed to execute {}: {e}", self.binary))
            })?;

        let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(ModemError::ParseError(format!(
                "{} exited with {}: {}",
                self.binary,
                output.status,
                stderr.trim()
            )));
        }
        Ok(stdout)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn system_modem_runner_reports_missing_binary_and_runs_echo() {
        let missing = SystemModemRunner::new("definitely-missing-omnisim-mmcli-bin");
        assert!(missing.run(&["-L"]).is_err());

        let echo = SystemModemRunner::new("echo");
        let out = echo.run(&["omnisim-modem-ok"]).unwrap();
        assert_eq!(out.trim(), "omnisim-modem-ok");
    }
}
