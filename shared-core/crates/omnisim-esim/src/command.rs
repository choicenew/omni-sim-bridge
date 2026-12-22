//! `estkme-group/lpac` CLI command argument builder.

use crate::parser::EsimError;

/// Validated command variants for invoking the external `lpac` CLI subprocess.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LpacCommand {
    ChipInfo,
    ProfileList,
    ProfileEnable {
        iccid: String,
    },
    ProfileDisable {
        iccid: String,
    },
    ProfileDelete {
        iccid: String,
    },
    ProfileNickname {
        iccid: String,
        nickname: String,
    },
    ProfileDownload {
        smdp: String,
        matching_id: String,
        confirmation_code: Option<String>,
    },
}

fn validate_iccid(iccid: &str) -> Result<String, EsimError> {
    let trimmed = iccid.trim();
    if !(18..=22).contains(&trimmed.len())
        || !trimmed.bytes().all(|b| b.is_ascii_hexdigit())
    {
        return Err(EsimError::InvalidInput(format!(
            "invalid ICCID: {trimmed:?}"
        )));
    }
    Ok(trimmed.to_string())
}

impl LpacCommand {
    pub fn chip_info() -> Self {
        Self::ChipInfo
    }

    pub fn profile_list() -> Self {
        Self::ProfileList
    }

    pub fn profile_enable(iccid: impl Into<String>) -> Result<Self, EsimError> {
        Ok(Self::ProfileEnable {
            iccid: validate_iccid(&iccid.into())?,
        })
    }

    pub fn profile_disable(iccid: impl Into<String>) -> Result<Self, EsimError> {
        Ok(Self::ProfileDisable {
            iccid: validate_iccid(&iccid.into())?,
        })
    }

    pub fn profile_delete(iccid: impl Into<String>) -> Result<Self, EsimError> {
        Ok(Self::ProfileDelete {
            iccid: validate_iccid(&iccid.into())?,
        })
    }

    pub fn profile_nickname(
        iccid: impl Into<String>,
        nickname: impl Into<String>,
    ) -> Result<Self, EsimError> {
        let iccid = validate_iccid(&iccid.into())?;
        let nickname = nickname.into().trim().to_string();
        if nickname.is_empty() {
            return Err(EsimError::InvalidInput(
                "nickname must not be empty".to_string(),
            ));
        }
        Ok(Self::ProfileNickname { iccid, nickname })
    }

    pub fn profile_download(
        smdp: impl Into<String>,
        matching_id: impl Into<String>,
        confirmation_code: Option<String>,
    ) -> Result<Self, EsimError> {
        let smdp = smdp.into().trim().to_string();
        let matching_id = matching_id.into().trim().to_string();
        if smdp.is_empty() || smdp.chars().any(char::is_whitespace) {
            return Err(EsimError::InvalidInput(format!(
                "invalid SM-DP+ address: {smdp:?}"
            )));
        }
        if matching_id.is_empty() {
            return Err(EsimError::InvalidInput(
                "matching_id must not be empty".to_string(),
            ));
        }
        Ok(Self::ProfileDownload {
            smdp,
            matching_id,
            confirmation_code: confirmation_code
                .map(|c| c.trim().to_string())
                .filter(|c| !c.is_empty()),
        })
    }

    /// Returns the argv vector to pass directly to `std::process::Command::args`.
    pub fn to_args(&self) -> Vec<String> {
        match self {
            LpacCommand::ChipInfo => vec!["chip".into(), "info".into()],
            LpacCommand::ProfileList => vec!["profile".into(), "list".into()],
            LpacCommand::ProfileEnable { iccid } => {
                vec!["profile".into(), "enable".into(), iccid.clone()]
            }
            LpacCommand::ProfileDisable { iccid } => {
                vec!["profile".into(), "disable".into(), iccid.clone()]
            }
            LpacCommand::ProfileDelete { iccid } => {
                vec!["profile".into(), "delete".into(), iccid.clone()]
            }
            LpacCommand::ProfileNickname { iccid, nickname } => vec![
                "profile".into(),
                "nickname".into(),
                iccid.clone(),
                nickname.clone(),
            ],
            LpacCommand::ProfileDownload {
                smdp,
                matching_id,
                confirmation_code,
            } => {
                let mut args = vec![
                    "profile".into(),
                    "download".into(),
                    "-s".into(),
                    smdp.clone(),
                    "-m".into(),
                    matching_id.clone(),
                ];
                if let Some(code) = confirmation_code {
                    args.push("-c".into());
                    args.push(code.clone());
                }
                args
            }
        }
    }
}
