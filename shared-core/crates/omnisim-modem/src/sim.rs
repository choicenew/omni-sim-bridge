//! Multi-line SIM/eSIM models (matching SimAdmin-Enhance) and `lpac` JSON output parser.

use std::collections::HashMap;
use std::fmt;

use crate::error::ModemError;

/// Logical line identifier mapping to a physical SIM or active eSIM slot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct LineId(pub u8);

impl LineId {
    pub fn slot_index(&self) -> u8 {
        self.0
    }
}

impl From<u8> for LineId {
    fn from(v: u8) -> Self {
        LineId(v)
    }
}

impl fmt::Display for LineId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line-{}", self.0)
    }
}

/// Runtime info for a SIM/eSIM slot on a bridge node.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SimSlotInfo {
    pub line_id: LineId,
    pub slot_index: u8,
    pub present: bool,
    pub iccid: Option<String>,
    pub imsi: Option<String>,
    pub carrier_name: Option<String>,
    pub phone_number: Option<String>,
    pub is_esim: bool,
}

/// eSIM profile descriptor matching SimAdmin-Enhance / `lpac` output.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EsimProfile {
    pub iccid: String,
    pub nickname: Option<String>,
    pub enabled: bool,
    pub provider: Option<String>,
    pub aid: Option<String>,
}

/// Parses `lpac profile list` JSON output (wrapped envelope or raw JSON array).
///
/// Supported shapes:
/// - `{"type":"lpa","payload":{"code":0,"message":"success","data":[...]}}`
/// - `[{"iccid":"...","state":"enabled","profileNickname":"...","serviceProviderName":"..."}]`
pub fn parse_lpac_profiles(json: &str) -> Result<Vec<EsimProfile>, ModemError> {
    let mut parser = JsonParser::new(json);
    let root = parser.parse_value()?;
    parser.skip_ws();
    if !parser.is_eof() {
        return Err(ModemError::ParseError("trailing characters in JSON".to_string()));
    }

    let arr = match root {
        JsonVal::Array(items) => items,
        JsonVal::Object(map) => {
            let payload = map.get("payload").ok_or_else(|| {
                ModemError::ParseError("missing 'payload' object in lpac envelope".to_string())
            })?;
            let JsonVal::Object(payload_map) = payload else {
                return Err(ModemError::ParseError("'payload' must be an object".to_string()));
            };
            if let Some(JsonVal::Number(code)) = payload_map.get("code") {
                if *code != 0 {
                    let message = match payload_map.get("message") {
                        Some(JsonVal::String(s)) => s.clone(),
                        _ => "unknown lpac error".to_string(),
                    };
                    return Err(ModemError::LpacError {
                        code: *code,
                        message,
                    });
                }
            }
            match payload_map.get("data") {
                Some(JsonVal::Array(items)) => items.clone(),
                Some(JsonVal::Null) => Vec::new(),
                _ => {
                    return Err(ModemError::ParseError(
                        "missing or invalid 'payload.data' array".to_string(),
                    ))
                }
            }
        }
        _ => {
            return Err(ModemError::ParseError(
                "expected lpac envelope object or profile array".to_string(),
            ))
        }
    };

    let mut profiles = Vec::with_capacity(arr.len());
    for item in arr {
        let JsonVal::Object(obj) = item else {
            return Err(ModemError::ParseError(
                "each eSIM profile entry must be a JSON object".to_string(),
            ));
        };
        let iccid = match obj.get("iccid") {
            Some(JsonVal::String(s)) if !s.trim().is_empty() => s.trim().to_string(),
            _ => {
                return Err(ModemError::ParseError(
                    "eSIM profile missing 'iccid'".to_string(),
                ))
            }
        };
        let nickname = get_non_empty_string(&obj, "profileNickname")
            .or_else(|| get_non_empty_string(&obj, "nickname"))
            .or_else(|| get_non_empty_string(&obj, "profileName"));
        let provider = get_non_empty_string(&obj, "serviceProviderName")
            .or_else(|| get_non_empty_string(&obj, "provider"));
        let aid = get_non_empty_string(&obj, "isdpAid")
            .or_else(|| get_non_empty_string(&obj, "aid"));

        let enabled = match obj.get("state") {
            Some(JsonVal::String(s)) => s.eq_ignore_ascii_case("enabled"),
            _ => match obj.get("enabled") {
                Some(JsonVal::Bool(b)) => *b,
                _ => false,
            },
        };

        profiles.push(EsimProfile {
            iccid,
            nickname,
            enabled,
            provider,
            aid,
        });
    }

    Ok(profiles)
}

fn get_non_empty_string(obj: &HashMap<String, JsonVal>, key: &str) -> Option<String> {
    match obj.get(key) {
        Some(JsonVal::String(s)) if !s.trim().is_empty() => Some(s.trim().to_string()),
        _ => None,
    }
}

#[derive(Debug, Clone)]
enum JsonVal {
    Object(HashMap<String, JsonVal>),
    Array(Vec<JsonVal>),
    String(String),
    Number(i64),
    Bool(bool),
    Null,
}

struct JsonParser<'a> {
    src: &'a str,
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> JsonParser<'a> {
    fn new(src: &'a str) -> Self {
        Self {
            src,
            bytes: src.as_bytes(),
            pos: 0,
        }
    }

    fn is_eof(&self) -> bool {
        self.pos >= self.bytes.len()
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn skip_ws(&mut self) {
        while let Some(b) = self.peek() {
            if matches!(b, b' ' | b'\t' | b'\r' | b'\n') {
                self.pos += 1;
            } else {
                break;
            }
        }
    }

    fn expect(&mut self, expected: u8) -> Result<(), ModemError> {
        match self.peek() {
            Some(b) if b == expected => {
                self.pos += 1;
                Ok(())
            }
            Some(b) => Err(ModemError::ParseError(format!(
                "expected '{}' got '{}' at byte {}",
                expected as char, b as char, self.pos
            ))),
            None => Err(ModemError::ParseError("unexpected EOF".to_string())),
        }
    }

    fn parse_value(&mut self) -> Result<JsonVal, ModemError> {
        self.skip_ws();
        match self.peek() {
            Some(b'{') => self.parse_object(),
            Some(b'[') => self.parse_array(),
            Some(b'"') => self.parse_string().map(JsonVal::String),
            Some(b't') if self.src[self.pos..].starts_with("true") => {
                self.pos += 4;
                Ok(JsonVal::Bool(true))
            }
            Some(b'f') if self.src[self.pos..].starts_with("false") => {
                self.pos += 5;
                Ok(JsonVal::Bool(false))
            }
            Some(b'n') if self.src[self.pos..].starts_with("null") => {
                self.pos += 4;
                Ok(JsonVal::Null)
            }
            Some(b) if b == b'-' || b.is_ascii_digit() => self.parse_number().map(JsonVal::Number),
            Some(b) => Err(ModemError::ParseError(format!(
                "unexpected byte '{}' at {}",
                b as char, self.pos
            ))),
            None => Err(ModemError::ParseError("unexpected EOF".to_string())),
        }
    }

    fn parse_object(&mut self) -> Result<JsonVal, ModemError> {
        self.expect(b'{')?;
        self.skip_ws();
        let mut map = HashMap::new();
        if self.peek() == Some(b'}') {
            self.pos += 1;
            return Ok(JsonVal::Object(map));
        }
        loop {
            self.skip_ws();
            let key = self.parse_string()?;
            self.skip_ws();
            self.expect(b':')?;
            let val = self.parse_value()?;
            map.insert(key, val);
            self.skip_ws();
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b'}') => {
                    self.pos += 1;
                    break;
                }
                _ => {
                    return Err(ModemError::ParseError(format!(
                        "expected ',' or '}}' at byte {}",
                        self.pos
                    )))
                }
            }
        }
        Ok(JsonVal::Object(map))
    }

    fn parse_array(&mut self) -> Result<JsonVal, ModemError> {
        self.expect(b'[')?;
        self.skip_ws();
        let mut items = Vec::new();
        if self.peek() == Some(b']') {
            self.pos += 1;
            return Ok(JsonVal::Array(items));
        }
        loop {
            items.push(self.parse_value()?);
            self.skip_ws();
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b']') => {
                    self.pos += 1;
                    break;
                }
                _ => {
                    return Err(ModemError::ParseError(format!(
                        "expected ',' or ']' at byte {}",
                        self.pos
                    )))
                }
            }
        }
        Ok(JsonVal::Array(items))
    }

    fn parse_number(&mut self) -> Result<i64, ModemError> {
        let start = self.pos;
        if self.peek() == Some(b'-') {
            self.pos += 1;
        }
        while let Some(b) = self.peek() {
            if b.is_ascii_digit() {
                self.pos += 1;
            } else {
                break;
            }
        }
        let s = &self.src[start..self.pos];
        s.parse::<i64>()
            .map_err(|_| ModemError::ParseError(format!("invalid integer: {s}")))
    }

    fn parse_string(&mut self) -> Result<String, ModemError> {
        self.expect(b'"')?;
        let mut out = String::new();
        while self.pos < self.bytes.len() {
            let ch = self.src[self.pos..].chars().next().unwrap();
            self.pos += ch.len_utf8();
            match ch {
                '"' => return Ok(out),
                '\\' => {
                    let esc = self.src[self.pos..]
                        .chars()
                        .next()
                        .ok_or_else(|| ModemError::ParseError("unexpected EOF in escape".to_string()))?;
                    self.pos += esc.len_utf8();
                    match esc {
                        '"' => out.push('"'),
                        '\\' => out.push('\\'),
                        '/' => out.push('/'),
                        'n' => out.push('\n'),
                        'r' => out.push('\r'),
                        't' => out.push('\t'),
                        'b' => out.push('\u{08}'),
                        'f' => out.push('\u{0C}'),
                        'u' => {
                            if self.pos + 4 > self.bytes.len() {
                                return Err(ModemError::ParseError("short \\u escape".to_string()));
                            }
                            let hex = &self.src[self.pos..self.pos + 4];
                            self.pos += 4;
                            let code = u32::from_str_radix(hex, 16)
                                .map_err(|_| ModemError::ParseError(format!("invalid \\u{hex}")))?;
                            if let Some(decoded) = char::from_u32(code) {
                                out.push(decoded);
                            }
                        }
                        other => {
                            return Err(ModemError::ParseError(format!("invalid escape \\{other}")))
                        }
                    }
                }
                c => out.push(c),
            }
        }
        Err(ModemError::ParseError("unterminated string".to_string()))
    }
}
