//! AT command builders and response parsers for cellular modems.

use crate::error::ModemError;

/// Returns the AT command to query signal quality (`AT+CSQ`).
pub fn cmd_csq() -> &'static str {
    "AT+CSQ"
}

/// Returns the AT command to query network registration status (`AT+CREG?`).
pub fn cmd_creg_query() -> &'static str {
    "AT+CREG?"
}

/// Returns the AT command to query the SIM IMSI (`AT+CIMI`).
pub fn cmd_cimi() -> &'static str {
    "AT+CIMI"
}

/// Returns the AT command to switch SMS format to text mode (`AT+CMGF=1`).
pub fn cmd_cmgf_text() -> &'static str {
    "AT+CMGF=1"
}

/// Returns the AT command to hang up the active call (`ATH`).
pub fn cmd_hangup() -> &'static str {
    "ATH"
}

/// Returns the AT command to query the subscriber phone number(s) (`AT+CNUM`).
pub fn cmd_cnum() -> &'static str {
    "AT+CNUM"
}

fn validate_dial_number(number: &str) -> Result<String, ModemError> {
    let trimmed = number.trim();
    if trimmed.is_empty() {
        return Err(ModemError::InvalidInput(
            "dial number must not be empty".to_string(),
        ));
    }
    let valid = trimmed
        .chars()
        .all(|c| c.is_ascii_digit() || matches!(c, '+' | '*' | '#' | ',' | 'p' | 'w'));
    if !valid {
        return Err(ModemError::InvalidInput(format!(
            "dial number contains invalid characters: {trimmed:?}"
        )));
    }
    Ok(trimmed.to_string())
}

/// Builds a standard voice dial command (`ATD<number>;`).
pub fn cmd_dial(number: &str) -> Result<String, ModemError> {
    let clean = validate_dial_number(number)?;
    Ok(format!("ATD{clean};"))
}

/// Builds an extended `AT+ATD<number>;` voice dial command.
pub fn cmd_atd(number: &str) -> Result<String, ModemError> {
    let clean = validate_dial_number(number)?;
    Ok(format!("AT+ATD{clean};"))
}

/// Returns true if a modem response contains a standalone `OK` line.
pub fn is_ok_response(resp: &str) -> bool {
    resp.lines().any(|line| line.trim() == "OK")
}

/// Parsed `+CSQ: <rssi>,<ber>` signal quality response.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SignalQuality {
    /// 0..=31 or 99 (unknown/not detectable).
    pub rssi: u8,
    /// 0..=7 or 99 (unknown/not detectable).
    pub ber: u8,
}

impl SignalQuality {
    /// Converts GSM RSSI index to dBm per 3GPP TS 27.007 (`-113 + 2 * rssi`).
    /// Returns `None` when `rssi == 99` or out of range.
    pub fn rssi_dbm(&self) -> Option<i16> {
        if self.rssi <= 31 {
            Some(-113 + 2 * (self.rssi as i16))
        } else {
            None
        }
    }
}

/// Parses an `AT+CSQ` response (e.g. `"+CSQ: 18,99\r\nOK"`).
pub fn parse_csq(resp: &str) -> Result<SignalQuality, ModemError> {
    let line = resp
        .lines()
        .map(str::trim)
        .find(|l| l.starts_with("+CSQ:"))
        .ok_or_else(|| ModemError::ParseError("missing +CSQ: line".to_string()))?;

    let payload = line["+CSQ:".len()..].trim();
    let mut parts = payload.split(',').map(str::trim);
    let rssi = parts
        .next()
        .ok_or_else(|| ModemError::ParseError("missing rssi".to_string()))?
        .parse::<u8>()
        .map_err(|_| ModemError::ParseError("invalid rssi value".to_string()))?;
    let ber = parts
        .next()
        .ok_or_else(|| ModemError::ParseError("missing ber".to_string()))?
        .parse::<u8>()
        .map_err(|_| ModemError::ParseError("invalid ber value".to_string()))?;

    if (rssi > 31 && rssi != 99) || (ber > 7 && ber != 99) {
        return Err(ModemError::ParseError(format!(
            "out-of-range CSQ values: rssi={rssi}, ber={ber}"
        )));
    }
    Ok(SignalQuality { rssi, ber })
}

/// 3GPP TS 27.007 `+CREG` registration state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegistrationStatus {
    NotRegistered,
    RegisteredHome,
    Searching,
    Denied,
    Unknown,
    RegisteredRoaming,
}

impl RegistrationStatus {
    pub fn from_code(code: u8) -> Result<Self, ModemError> {
        match code {
            0 => Ok(RegistrationStatus::NotRegistered),
            1 => Ok(RegistrationStatus::RegisteredHome),
            2 => Ok(RegistrationStatus::Searching),
            3 => Ok(RegistrationStatus::Denied),
            4 => Ok(RegistrationStatus::Unknown),
            5 => Ok(RegistrationStatus::RegisteredRoaming),
            other => Err(ModemError::ParseError(format!(
                "unknown +CREG stat code: {other}"
            ))),
        }
    }

    pub fn is_registered(&self) -> bool {
        matches!(
            self,
            RegistrationStatus::RegisteredHome | RegistrationStatus::RegisteredRoaming
        )
    }
}

/// Parsed `+CREG: <n>,<stat>[,<lac>,<ci>]` response.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NetworkRegistration {
    pub stat_n: u8,
    pub status: RegistrationStatus,
    pub lac: Option<String>,
    pub ci: Option<String>,
}

/// Parses an `AT+CREG?` response.
pub fn parse_creg(resp: &str) -> Result<NetworkRegistration, ModemError> {
    let line = resp
        .lines()
        .map(str::trim)
        .find(|l| l.starts_with("+CREG:"))
        .ok_or_else(|| ModemError::ParseError("missing +CREG: line".to_string()))?;

    let payload = line["+CREG:".len()..].trim();
    let parts: Vec<&str> = payload.split(',').map(str::trim).collect();
    if parts.len() < 2 {
        return Err(ModemError::ParseError(
            "expected at least <n>,<stat> in +CREG response".to_string(),
        ));
    }

    let stat_n = parts[0]
        .parse::<u8>()
        .map_err(|_| ModemError::ParseError("invalid +CREG <n> value".to_string()))?;
    let stat_code = parts[1]
        .parse::<u8>()
        .map_err(|_| ModemError::ParseError("invalid +CREG <stat> value".to_string()))?;
    let status = RegistrationStatus::from_code(stat_code)?;

    let lac = parts
        .get(2)
        .map(|s| s.trim_matches('"').to_string())
        .filter(|s| !s.is_empty());
    let ci = parts
        .get(3)
        .map(|s| s.trim_matches('"').to_string())
        .filter(|s| !s.is_empty());

    Ok(NetworkRegistration {
        stat_n,
        status,
        lac,
        ci,
    })
}

/// Parses an `AT+CIMI` response, returning the 14-to-16 digit IMSI string.
pub fn parse_cimi(resp: &str) -> Result<String, ModemError> {
    for raw in resp.lines() {
        let line = raw.trim();
        if line.is_empty() || line == "OK" || line == cmd_cimi() {
            continue;
        }
        if (14..=16).contains(&line.len()) && line.bytes().all(|b| b.is_ascii_digit()) {
            return Ok(line.to_string());
        }
    }
    Err(ModemError::ParseError(
        "no valid IMSI found in AT+CIMI response".to_string(),
    ))
}

/// Parsed subscriber number entry from `+CNUM: <alpha>,<number>,<type>`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubscriberNumber {
    pub alpha: Option<String>,
    pub number: String,
    pub num_type: Option<u8>,
}

/// Parses one or more `+CNUM:` lines from an `AT+CNUM` response.
pub fn parse_cnum(resp: &str) -> Result<Vec<SubscriberNumber>, ModemError> {
    let mut entries = Vec::new();
    for raw in resp.lines() {
        let line = raw.trim();
        if !line.starts_with("+CNUM:") {
            continue;
        }
        let payload = line["+CNUM:".len()..].trim();
        let parts = split_csv_quoted(payload);
        if parts.len() < 2 {
            return Err(ModemError::ParseError(format!(
                "invalid +CNUM entry: {line}"
            )));
        }
        let alpha = {
            let a = parts[0].trim().trim_matches('"');
            if a.is_empty() {
                None
            } else {
                Some(a.to_string())
            }
        };
        let number = parts[1].trim().trim_matches('"').to_string();
        if number.is_empty() {
            continue;
        }
        let num_type = parts
            .get(2)
            .and_then(|s| s.trim().parse::<u8>().ok());
        entries.push(SubscriberNumber {
            alpha,
            number,
            num_type,
        });
    }
    Ok(entries)
}

fn split_csv_quoted(input: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut in_quotes = false;
    for ch in input.chars() {
        match ch {
            '"' => {
                in_quotes = !in_quotes;
                cur.push(ch);
            }
            ',' if !in_quotes => {
                out.push(std::mem::take(&mut cur));
            }
            c => cur.push(c),
        }
    }
    out.push(cur);
    out
}
