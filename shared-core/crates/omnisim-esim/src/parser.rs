//! Zero-dependency JSON output parser for `lpac profile list`.

use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EsimError {
    InvalidInput(String),
    ParseError(String),
    LpacError { code: i64, message: String },
    RunnerError(String),
    ProfileNotFound(String),
}

impl std::fmt::Display for EsimError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EsimError::InvalidInput(msg) => write!(f, "invalid input: {msg}"),
            EsimError::ParseError(msg) => write!(f, "parse error: {msg}"),
            EsimError::LpacError { code, message } => {
                write!(f, "lpac error ({code}): {message}")
            }
            EsimError::RunnerError(msg) => write!(f, "lpac runner error: {msg}"),
            EsimError::ProfileNotFound(iccid) => write!(f, "eSIM profile not found: {iccid}"),
        }
    }
}

impl std::error::Error for EsimError {}

/// eSIM profile parsed from `lpac profile list`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EsimProfile {
    pub iccid: String,
    pub isdp_aid: Option<String>,
    pub nickname: Option<String>,
    pub provider: Option<String>,
    pub enabled: bool,
}

/// Parses `lpac` JSON output into a list of `EsimProfile` entries.
///
/// Supports:
/// - `{"type":"lpa","payload":{"code":0,"message":"success","data":[...]}}`
/// - `[{"iccid":"...","state":"enabled|disabled",...}]`
pub fn parse_lpac_profiles(json: &str) -> Result<Vec<EsimProfile>, EsimError> {
    let mut parser = JsonParser::new(json);
    let root = parser.parse_value()?;
    parser.skip_ws();
    if !parser.is_eof() {
        return Err(EsimError::ParseError(
            "trailing characters in JSON".to_string(),
        ));
    }

    let items = match root {
        JsonVal::Array(arr) => arr,
        JsonVal::Object(map) => {
            let payload = map.get("payload").ok_or_else(|| {
                EsimError::ParseError("missing 'payload' object in lpac response".to_string())
            })?;
            let JsonVal::Object(payload_map) = payload else {
                return Err(EsimError::ParseError(
                    "'payload' must be a JSON object".to_string(),
                ));
            };
            if let Some(JsonVal::Number(code)) = payload_map.get("code") {
                if *code != 0 {
                    let message = match payload_map.get("message") {
                        Some(JsonVal::String(s)) => s.clone(),
                        _ => "unknown lpac error".to_string(),
                    };
                    return Err(EsimError::LpacError {
                        code: *code,
                        message,
                    });
                }
            }
            match payload_map.get("data") {
                Some(JsonVal::Array(arr)) => arr.clone(),
                Some(JsonVal::Null) => Vec::new(),
                _ => {
                    return Err(EsimError::ParseError(
                        "missing or invalid 'payload.data' array".to_string(),
                    ))
                }
            }
        }
        _ => {
            return Err(EsimError::ParseError(
                "expected lpac envelope object or profile array".to_string(),
            ))
        }
    };

    let mut profiles = Vec::with_capacity(items.len());
    for item in items {
        let JsonVal::Object(obj) = item else {
            return Err(EsimError::ParseError(
                "each profile entry must be a JSON object".to_string(),
            ));
        };
        let iccid = get_non_empty_string(&obj, "iccid")
            .ok_or_else(|| EsimError::ParseError("profile missing 'iccid'".to_string()))?;
        let isdp_aid =
            get_non_empty_string(&obj, "isdpAid").or_else(|| get_non_empty_string(&obj, "aid"));
        let nickname = get_non_empty_string(&obj, "profileNickname")
            .or_else(|| get_non_empty_string(&obj, "nickname"))
            .or_else(|| get_non_empty_string(&obj, "profileName"));
        let provider = get_non_empty_string(&obj, "serviceProviderName")
            .or_else(|| get_non_empty_string(&obj, "provider"));
        let enabled = match obj.get("state").or_else(|| obj.get("profileState")) {
            Some(JsonVal::String(s)) => s.eq_ignore_ascii_case("enabled"),
            _ => match obj.get("enabled") {
                Some(JsonVal::Bool(b)) => *b,
                _ => false,
            },
        };

        profiles.push(EsimProfile {
            iccid,
            isdp_aid,
            nickname,
            provider,
            enabled,
        });
    }

    Ok(profiles)
}

/// Checks an `lpac` envelope JSON response for a non-zero error code.
pub fn check_lpac_ok(json: &str) -> Result<(), EsimError> {
    let mut parser = JsonParser::new(json);
    let root = parser.parse_value()?;
    let JsonVal::Object(map) = root else {
        return Err(EsimError::ParseError(
            "expected lpac JSON object".to_string(),
        ));
    };
    let Some(JsonVal::Object(payload)) = map.get("payload") else {
        return Err(EsimError::ParseError(
            "missing 'payload' object in lpac response".to_string(),
        ));
    };
    if let Some(JsonVal::Number(code)) = payload.get("code") {
        if *code != 0 {
            let message = match payload.get("message") {
                Some(JsonVal::String(s)) => s.clone(),
                _ => "unknown lpac error".to_string(),
            };
            return Err(EsimError::LpacError {
                code: *code,
                message,
            });
        }
    }
    Ok(())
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

    fn expect(&mut self, expected: u8) -> Result<(), EsimError> {
        match self.peek() {
            Some(b) if b == expected => {
                self.pos += 1;
                Ok(())
            }
            Some(b) => Err(EsimError::ParseError(format!(
                "expected '{}' got '{}' at byte {}",
                expected as char, b as char, self.pos
            ))),
            None => Err(EsimError::ParseError("unexpected EOF".to_string())),
        }
    }

    fn parse_value(&mut self) -> Result<JsonVal, EsimError> {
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
            Some(b) => Err(EsimError::ParseError(format!(
                "unexpected byte '{}' at {}",
                b as char, self.pos
            ))),
            None => Err(EsimError::ParseError("unexpected EOF".to_string())),
        }
    }

    fn parse_object(&mut self) -> Result<JsonVal, EsimError> {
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
                    return Err(EsimError::ParseError(format!(
                        "expected ',' or '}}' at byte {}",
                        self.pos
                    )))
                }
            }
        }
        Ok(JsonVal::Object(map))
    }

    fn parse_array(&mut self) -> Result<JsonVal, EsimError> {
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
                    return Err(EsimError::ParseError(format!(
                        "expected ',' or ']' at byte {}",
                        self.pos
                    )))
                }
            }
        }
        Ok(JsonVal::Array(items))
    }

    fn parse_number(&mut self) -> Result<i64, EsimError> {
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
            .map_err(|_| EsimError::ParseError(format!("invalid integer: {s}")))
    }

    fn parse_string(&mut self) -> Result<String, EsimError> {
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
                        .ok_or_else(|| {
                            EsimError::ParseError("unexpected EOF in escape".to_string())
                        })?;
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
                                return Err(EsimError::ParseError("short \\u escape".to_string()));
                            }
                            let hex = &self.src[self.pos..self.pos + 4];
                            self.pos += 4;
                            let code = u32::from_str_radix(hex, 16)
                                .map_err(|_| EsimError::ParseError(format!("invalid \\u{hex}")))?;
                            if let Some(decoded) = char::from_u32(code) {
                                out.push(decoded);
                            }
                        }
                        other => {
                            return Err(EsimError::ParseError(format!("invalid escape \\{other}")))
                        }
                    }
                }
                c => out.push(c),
            }
        }
        Err(EsimError::ParseError("unterminated string".to_string()))
    }
}
