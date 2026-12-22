//! Escape-safe, zero-dependency JSON backup serializer and deserializer for SMS messages.

use crate::model::SmsMessage;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BackupError {
    UnexpectedEof,
    UnexpectedChar(char, usize),
    InvalidEscape(String),
    InvalidNumber(String),
    MissingField(&'static str),
    InvalidType(&'static str),
}

impl std::fmt::Display for BackupError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BackupError::UnexpectedEof => write!(f, "unexpected end of JSON input"),
            BackupError::UnexpectedChar(c, pos) => {
                write!(f, "unexpected character {c:?} at byte {pos}")
            }
            BackupError::InvalidEscape(s) => write!(f, "invalid JSON escape sequence: {s}"),
            BackupError::InvalidNumber(s) => write!(f, "invalid JSON integer: {s}"),
            BackupError::MissingField(name) => write!(f, "missing required SMS field: {name}"),
            BackupError::InvalidType(name) => write!(f, "invalid type for SMS field: {name}"),
        }
    }
}

impl std::error::Error for BackupError {}

fn push_escaped_json_string(out: &mut String, value: &str) {
    out.push('"');
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0C}' => out.push_str("\\f"),
            c if (c as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

/// Serializes a slice of `SmsMessage` into a JSON array string.
pub fn serialize_backup(messages: &[SmsMessage]) -> String {
    let mut out = String::from("[");
    for (idx, msg) in messages.iter().enumerate() {
        if idx > 0 {
            out.push(',');
        }
        out.push('{');
        out.push_str("\"sim_slot\":");
        out.push_str(&msg.sim_slot.to_string());
        out.push_str(",\"sender\":");
        push_escaped_json_string(&mut out, &msg.sender);
        out.push_str(",\"body\":");
        push_escaped_json_string(&mut out, &msg.body);
        out.push_str(",\"ts_ms\":");
        out.push_str(&msg.ts_ms.to_string());
        out.push_str(",\"node_id\":");
        push_escaped_json_string(&mut out, &msg.node_id);
        out.push_str(",\"msg_id\":");
        push_escaped_json_string(&mut out, &msg.msg_id);
        out.push('}');
    }
    out.push(']');
    out
}

/// Deserializes a JSON array string back into `Vec<SmsMessage>`.
pub fn deserialize_backup(json: &str) -> Result<Vec<SmsMessage>, BackupError> {
    let mut p = Parser::new(json);
    p.skip_ws();
    p.expect_byte(b'[')?;
    p.skip_ws();

    let mut items = Vec::new();
    if p.peek_byte() == Some(b']') {
        p.pos += 1;
        p.skip_ws();
        if !p.is_eof() {
            return Err(p.unexpected_char_err());
        }
        return Ok(items);
    }

    loop {
        p.skip_ws();
        items.push(p.parse_sms_object()?);
        p.skip_ws();
        match p.peek_byte() {
            Some(b',') => {
                p.pos += 1;
            }
            Some(b']') => {
                p.pos += 1;
                break;
            }
            Some(_) => return Err(p.unexpected_char_err()),
            None => return Err(BackupError::UnexpectedEof),
        }
    }

    p.skip_ws();
    if !p.is_eof() {
        return Err(p.unexpected_char_err());
    }
    Ok(items)
}

struct Parser<'a> {
    src: &'a str,
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Parser<'a> {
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

    fn peek_byte(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn skip_ws(&mut self) {
        while let Some(b) = self.peek_byte() {
            if matches!(b, b' ' | b'\t' | b'\r' | b'\n') {
                self.pos += 1;
            } else {
                break;
            }
        }
    }

    fn unexpected_char_err(&self) -> BackupError {
        let ch = self.src[self.pos..].chars().next().unwrap_or('\0');
        BackupError::UnexpectedChar(ch, self.pos)
    }

    fn expect_byte(&mut self, expected: u8) -> Result<(), BackupError> {
        match self.peek_byte() {
            Some(b) if b == expected => {
                self.pos += 1;
                Ok(())
            }
            Some(_) => Err(self.unexpected_char_err()),
            None => Err(BackupError::UnexpectedEof),
        }
    }

    fn parse_sms_object(&mut self) -> Result<SmsMessage, BackupError> {
        self.expect_byte(b'{')?;
        self.skip_ws();

        let mut sim_slot: Option<u8> = None;
        let mut sender: Option<String> = None;
        let mut body: Option<String> = None;
        let mut ts_ms: Option<u64> = None;
        let mut node_id: Option<String> = None;
        let mut msg_id: Option<String> = None;

        if self.peek_byte() == Some(b'}') {
            self.pos += 1;
            return Err(BackupError::MissingField("sim_slot"));
        }

        loop {
            self.skip_ws();
            let key = self.parse_string()?;
            self.skip_ws();
            self.expect_byte(b':')?;
            self.skip_ws();

            match key.as_str() {
                "sim_slot" => {
                    let n = self.parse_u64()?;
                    let slot = u8::try_from(n).map_err(|_| BackupError::InvalidType("sim_slot"))?;
                    sim_slot = Some(slot);
                }
                "sender" => sender = Some(self.parse_string()?),
                "body" => body = Some(self.parse_string()?),
                "ts_ms" => ts_ms = Some(self.parse_u64()?),
                "node_id" => node_id = Some(self.parse_string()?),
                "msg_id" => msg_id = Some(self.parse_string()?),
                _ => {
                    // Skip unknown JSON value for forward compatibility.
                    self.skip_value()?;
                }
            }

            self.skip_ws();
            match self.peek_byte() {
                Some(b',') => self.pos += 1,
                Some(b'}') => {
                    self.pos += 1;
                    break;
                }
                Some(_) => return Err(self.unexpected_char_err()),
                None => return Err(BackupError::UnexpectedEof),
            }
        }

        Ok(SmsMessage {
            sim_slot: sim_slot.ok_or(BackupError::MissingField("sim_slot"))?,
            sender: sender.ok_or(BackupError::MissingField("sender"))?,
            body: body.ok_or(BackupError::MissingField("body"))?,
            ts_ms: ts_ms.ok_or(BackupError::MissingField("ts_ms"))?,
            node_id: node_id.ok_or(BackupError::MissingField("node_id"))?,
            msg_id: msg_id.ok_or(BackupError::MissingField("msg_id"))?,
        })
    }

    fn parse_u64(&mut self) -> Result<u64, BackupError> {
        let start = self.pos;
        while let Some(b) = self.peek_byte() {
            if b.is_ascii_digit() {
                self.pos += 1;
            } else {
                break;
            }
        }
        if self.pos == start {
            return Err(BackupError::InvalidNumber(String::new()));
        }
        let s = &self.src[start..self.pos];
        s.parse::<u64>()
            .map_err(|_| BackupError::InvalidNumber(s.to_string()))
    }

    fn parse_hex4(&mut self) -> Result<u16, BackupError> {
        if self.pos + 4 > self.bytes.len() {
            return Err(BackupError::UnexpectedEof);
        }
        let hex = &self.src[self.pos..self.pos + 4];
        self.pos += 4;
        u16::from_str_radix(hex, 16)
            .map_err(|_| BackupError::InvalidEscape(format!("\\u{hex}")))
    }

    fn parse_string(&mut self) -> Result<String, BackupError> {
        self.expect_byte(b'"')?;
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
                        .ok_or(BackupError::UnexpectedEof)?;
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
                            let code = self.parse_hex4()?;
                            if (0xD800..=0xDBFF).contains(&code) {
                                // High surrogate: expect \uXXXX low surrogate
                                if !self.src[self.pos..].starts_with("\\u") {
                                    return Err(BackupError::InvalidEscape(
                                        "missing low surrogate".to_string(),
                                    ));
                                }
                                self.pos += 2;
                                let low = self.parse_hex4()?;
                                if !(0xDC00..=0xDFFF).contains(&low) {
                                    return Err(BackupError::InvalidEscape(
                                        "invalid low surrogate".to_string(),
                                    ));
                                }
                                let combined = 0x10000
                                    + (((code - 0xD800) as u32) << 10)
                                    + ((low - 0xDC00) as u32);
                                let decoded = char::from_u32(combined).ok_or_else(|| {
                                    BackupError::InvalidEscape("invalid scalar".to_string())
                                })?;
                                out.push(decoded);
                            } else {
                                let decoded = char::from_u32(code as u32).ok_or_else(|| {
                                    BackupError::InvalidEscape(format!("\\u{code:04x}"))
                                })?;
                                out.push(decoded);
                            }
                        }
                        other => return Err(BackupError::InvalidEscape(format!("\\{other}"))),
                    }
                }
                c => out.push(c),
            }
        }
        Err(BackupError::UnexpectedEof)
    }

    fn skip_value(&mut self) -> Result<(), BackupError> {
        self.skip_ws();
        match self.peek_byte() {
            Some(b'"') => {
                let _ = self.parse_string()?;
                Ok(())
            }
            Some(b'{') => {
                self.pos += 1;
                self.skip_ws();
                if self.peek_byte() == Some(b'}') {
                    self.pos += 1;
                    return Ok(());
                }
                loop {
                    self.skip_ws();
                    let _ = self.parse_string()?;
                    self.skip_ws();
                    self.expect_byte(b':')?;
                    self.skip_value()?;
                    self.skip_ws();
                    match self.peek_byte() {
                        Some(b',') => self.pos += 1,
                        Some(b'}') => {
                            self.pos += 1;
                            return Ok(());
                        }
                        Some(_) => return Err(self.unexpected_char_err()),
                        None => return Err(BackupError::UnexpectedEof),
                    }
                }
            }
            Some(b'[') => {
                self.pos += 1;
                self.skip_ws();
                if self.peek_byte() == Some(b']') {
                    self.pos += 1;
                    return Ok(());
                }
                loop {
                    self.skip_value()?;
                    self.skip_ws();
                    match self.peek_byte() {
                        Some(b',') => self.pos += 1,
                        Some(b']') => {
                            self.pos += 1;
                            return Ok(());
                        }
                        Some(_) => return Err(self.unexpected_char_err()),
                        None => return Err(BackupError::UnexpectedEof),
                    }
                }
            }
            Some(b't') if self.src[self.pos..].starts_with("true") => {
                self.pos += 4;
                Ok(())
            }
            Some(b'f') if self.src[self.pos..].starts_with("false") => {
                self.pos += 5;
                Ok(())
            }
            Some(b'n') if self.src[self.pos..].starts_with("null") => {
                self.pos += 4;
                Ok(())
            }
            Some(b) if b.is_ascii_digit() || b == b'-' => {
                while let Some(c) = self.peek_byte() {
                    if c.is_ascii_digit() || matches!(c, b'-' | b'+' | b'.' | b'e' | b'E') {
                        self.pos += 1;
                    } else {
                        break;
                    }
                }
                Ok(())
            }
            Some(_) => Err(self.unexpected_char_err()),
            None => Err(BackupError::UnexpectedEof),
        }
    }
}
