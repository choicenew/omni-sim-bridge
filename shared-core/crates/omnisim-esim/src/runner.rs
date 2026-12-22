//! Real OS subprocess runner for `estkme-group/lpac` CLI.
//!
//! Invoking `lpac` as an external subprocess cleanly separates AGPL-3.0 `lpac`
//! from OmniSIM Bridge while supporting PC/SC, QMI, MBIM, and AT APDU backends.

use std::collections::BTreeMap;
use std::process::Command;

use crate::command::LpacCommand;
use crate::manager::LpacRunner;
use crate::parser::EsimError;

#[derive(Debug, Clone)]
pub struct SystemLpacRunner {
    pub binary_path: String,
    pub env: BTreeMap<String, String>,
}

impl SystemLpacRunner {
    pub fn new(binary_path: impl Into<String>) -> Self {
        Self {
            binary_path: binary_path.into(),
            env: BTreeMap::new(),
        }
    }

    pub fn with_env(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.env.insert(key.into(), value.into());
        self
    }
}

impl Default for SystemLpacRunner {
    fn default() -> Self {
        Self::new("lpac")
    }
}

impl LpacRunner for SystemLpacRunner {
    fn run(&mut self, command: &LpacCommand) -> Result<String, EsimError> {
        let args = command.to_args();
        let mut cmd = Command::new(&self.binary_path);
        cmd.args(&args);
        for (k, v) in &self.env {
            cmd.env(k, v);
        }
        let output = cmd
            .output()
            .map_err(|e| EsimError::RunnerError(format!("spawn '{}' failed: {e}", self.binary_path)))?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
            return Err(EsimError::RunnerError(format!(
                "lpac exited with {:?}: {}",
                output.status.code(),
                stderr
            )));
        }
        Ok(String::from_utf8_lossy(&output.stdout).to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn system_runner_executes_real_subprocess_and_reports_errors() {
        let mut runner = SystemLpacRunner::new("nonexistent-lpac-binary-omnisim-test");
        let err = runner.run(&LpacCommand::chip_info()).unwrap_err();
        assert!(matches!(err, EsimError::RunnerError(_)));

        // Cross-platform quick subprocess sanity check using echo on Unix.
        #[cfg(unix)]
        {
            let mut echo = SystemLpacRunner::new("echo");
            let out = echo.run(&LpacCommand::profile_list()).unwrap();
            assert_eq!(out.trim(), "profile list");
        }
    }
}
