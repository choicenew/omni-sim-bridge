//! OTP / verification code extractor supporting English, Chinese, and Persian SMS patterns.
//! Zero external dependencies (no regex crate).

const EN_KEYWORDS: &[&str] = &[
    "verification code",
    "verify code",
    "security code",
    "login code",
    "auth code",
    "one-time password",
    "one time password",
    "passcode",
    "otp",
    "code",
    "pin",
];

const ZH_KEYWORDS: &[&str] = &["验证码", "校验码", "动态码", "确认码", "安全码"];

const FA_KEYWORDS: &[&str] = &["کد تایید", "کد تأیید", "کد ورود", "رمز یکبار مصرف", "کد"];

/// Converts Persian (`۰`..`۹`) and Arabic-Indic (`٠`..`٩`) digits to ASCII `0`..`9`.
fn normalize_digits(input: &str) -> String {
    input
        .chars()
        .map(|c| match c {
            '۰'..='۹' => (b'0' + (c as u32 - '۰' as u32) as u8) as char,
            '٠'..='٩' => (b'0' + (c as u32 - '٠' as u32) as u8) as char,
            other => other,
        })
        .collect()
}

/// Extracts all standalone 4..=8 ASCII digit tokens along with their byte start offsets.
fn find_digit_tokens(text: &str) -> Vec<(usize, &str)> {
    let mut tokens = Vec::new();
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i].is_ascii_digit() {
            let start = i;
            while i < bytes.len() && bytes[i].is_ascii_digit() {
                i += 1;
            }
            let len = i - start;
            // Ensure not immediately glued to another ASCII letter inside a word like "abc12345"
            // (allow Chinese/Persian/punctuation/whitespace adjacency).
            let prev_is_ascii_alnum = start > 0 && bytes[start - 1].is_ascii_alphanumeric();
            let next_is_ascii_alnum = i < bytes.len() && bytes[i].is_ascii_alphanumeric();
            if (4..=8).contains(&len) && !prev_is_ascii_alnum && !next_is_ascii_alnum {
                tokens.push((start, &text[start..i]));
            }
        } else {
            i += 1;
        }
    }
    tokens
}

fn find_keyword_position(lower: &str, keywords: &[&str]) -> Option<(usize, usize)> {
    let mut best: Option<(usize, usize)> = None;
    for kw in keywords {
        if let Some(pos) = lower.find(kw) {
            let end = pos + kw.len();
            match best {
                None => best = Some((pos, end)),
                Some((bp, _)) if pos < bp => best = Some((pos, end)),
                _ => {}
            }
        }
    }
    best
}

/// Extracts a 4-to-8 digit OTP verification code from English, Chinese, or Persian SMS text.
pub fn extract_otp(body: &str) -> Option<String> {
    let normalized = normalize_digits(body);
    let lower = normalized.to_lowercase();

    let tokens = find_digit_tokens(&normalized);
    if tokens.is_empty() {
        return None;
    }

    // Try keyword-anchored extraction across EN, ZH, and FA.
    let keyword_hit = find_keyword_position(&lower, EN_KEYWORDS)
        .or_else(|| find_keyword_position(&lower, ZH_KEYWORDS))
        .or_else(|| find_keyword_position(&lower, FA_KEYWORDS));

    let (kw_start, kw_end) = keyword_hit?;

    // Prefer the closest digit token after the keyword; otherwise fallback to the closest before it.
    let after = tokens
        .iter()
        .filter(|(pos, _)| *pos >= kw_end)
        .min_by_key(|(pos, _)| pos - kw_end);
    if let Some((_, tok)) = after {
        return Some((*tok).to_string());
    }

    let before = tokens
        .iter()
        .filter(|(pos, tok)| pos + tok.len() <= kw_start)
        .min_by_key(|(pos, tok)| kw_start - (pos + tok.len()));
    before.map(|(_, tok)| (*tok).to_string())
}
