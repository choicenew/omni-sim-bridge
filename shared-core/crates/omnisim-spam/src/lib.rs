// OmniSIM Bridge Source-Available Noncommercial License
// Copyright (c) 2026 choicenew. All rights reserved.
// See LICENSE in the repository root for full terms.

//! Pluggable incoming-call spam screening and third-party lookup adapter
//! (supporting **YourCallYourRule** or any compatible HTTP query endpoint).
//!
//! Zero external dependencies. Local whitelist rules take highest precedence,
//! rules can be scoped per SIM slot, and third-party lookups fail open
//! (`SpamVerdict::Unknown`) on timeout or unreachable endpoints so legitimate
//! calls are never accidentally dropped.

use std::io::{Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpamVerdict {
    Allow,
    Silence,
    Block,
    Unknown,
}

impl SpamVerdict {
    pub fn as_wire(self) -> &'static str {
        match self {
            SpamVerdict::Allow => "allow",
            SpamVerdict::Silence => "silence",
            SpamVerdict::Block => "block",
            SpamVerdict::Unknown => "unknown",
        }
    }

    pub fn from_wire(value: &str) -> Self {
        match value.trim().to_ascii_lowercase().as_str() {
            "allow" | "whitelist" | "safe" => SpamVerdict::Allow,
            "silence" | "mute" => SpamVerdict::Silence,
            "block" | "spam" | "reject" => SpamVerdict::Block,
            _ => SpamVerdict::Unknown,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpamCheckResult {
    pub number: String,
    pub verdict: SpamVerdict,
    pub label: Option<String>,
    pub score: Option<u8>,
    pub source: String,
}

/// Simple deterministic local rule (exact, prefix `+1800*`, suffix `*0000`, or wildcard).
/// Scoped optionally to a single SIM slot for dual-SIM Work/Personal separation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpamRule {
    pub id: String,
    pub pattern: String,
    pub verdict: SpamVerdict,
    pub sim_slot: Option<u8>,
    pub label: Option<String>,
}

fn normalize_number(raw: &str) -> String {
    raw.chars()
        .filter(|c| c.is_ascii_digit() || *c == '+')
        .collect()
}

fn matches_pattern(number: &str, pattern: &str) -> bool {
    let p = pattern.trim();
    if p.is_empty() {
        return false;
    }
    if let Some(prefix) = p.strip_suffix('*') {
        if let Some(inner) = prefix.strip_prefix('*') {
            return number.contains(inner);
        }
        return number.starts_with(prefix);
    }
    if let Some(suffix) = p.strip_prefix('*') {
        return number.ends_with(suffix);
    }
    number == p
}

#[derive(Debug, Clone, Default)]
pub struct LocalSpamFilter {
    pub enabled: bool,
    pub rules: Vec<SpamRule>,
}

impl LocalSpamFilter {
    pub fn new(enabled: bool) -> Self {
        Self {
            enabled,
            rules: Vec::new(),
        }
    }

    pub fn add_rule(&mut self, rule: SpamRule) {
        self.rules.push(rule);
    }

    /// Evaluates an incoming call number against local rules.
    /// Precedence: `Allow` (whitelist) > `Block` > `Silence` > `Unknown`.
    pub fn check(&self, raw_number: &str, sim_slot: u8) -> SpamCheckResult {
        let number = normalize_number(raw_number);
        if !self.enabled {
            return SpamCheckResult {
                number,
                verdict: SpamVerdict::Allow,
                label: None,
                score: None,
                source: "disabled".to_string(),
            };
        }

        let matching = self.rules.iter().filter(|r| {
            r.sim_slot.map(|s| s == sim_slot).unwrap_or(true)
                && matches_pattern(&number, &r.pattern)
        });

        let mut matched_block: Option<&SpamRule> = None;
        let mut matched_silence: Option<&SpamRule> = None;

        for rule in matching {
            match rule.verdict {
                SpamVerdict::Allow => {
                    return SpamCheckResult {
                        number,
                        verdict: SpamVerdict::Allow,
                        label: rule.label.clone(),
                        score: Some(0),
                        source: "local_rule".to_string(),
                    };
                }
                SpamVerdict::Block if matched_block.is_none() => matched_block = Some(rule),
                SpamVerdict::Silence if matched_silence.is_none() => matched_silence = Some(rule),
                _ => {}
            }
        }

        if let Some(r) = matched_block {
            return SpamCheckResult {
                number,
                verdict: SpamVerdict::Block,
                label: r.label.clone(),
                score: Some(100),
                source: "local_rule".to_string(),
            };
        }
        if let Some(r) = matched_silence {
            return SpamCheckResult {
                number,
                verdict: SpamVerdict::Silence,
                label: r.label.clone(),
                score: Some(70),
                source: "local_rule".to_string(),
            };
        }

        SpamCheckResult {
            number,
            verdict: SpamVerdict::Unknown,
            label: None,
            score: None,
            source: "local_rule".to_string(),
        }
    }
}

/// Configuration for a third-party spam lookup provider such as **YourCallYourRule**.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpamProviderConfig {
    pub name: String,
    pub endpoint_url: String,
    pub api_token: Option<String>,
    pub timeout_ms: u64,
    pub enabled: bool,
}

impl SpamProviderConfig {
    pub fn your_call_your_rule(endpoint_url: impl Into<String>, api_token: Option<String>) -> Self {
        Self {
            name: "yourcallyourrule".to_string(),
            endpoint_url: endpoint_url.into().trim_end_matches('/').to_string(),
            api_token: api_token.filter(|s| !s.is_empty()),
            timeout_ms: 800,
            enabled: true,
        }
    }
}

fn extract_json_string(body: &str, key: &str) -> Option<String> {
    let needle = format!(r#""{key}""#);
    let idx = body.find(&needle)?;
    let rest = body[idx + needle.len()..].trim_start();
    let rest = rest.strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

fn extract_json_u8(body: &str, key: &str) -> Option<u8> {
    let needle = format!(r#""{key}""#);
    let idx = body.find(&needle)?;
    let rest = body[idx + needle.len()..].trim_start();
    let rest = rest.strip_prefix(':')?.trim_start();
    let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
    digits.parse::<u8>().ok()
}

fn parse_http_url(url: &str) -> Option<(String, u16, String)> {
    let rest = url.strip_prefix("http://")?;
    let (host_port, path) = match rest.find('/') {
        Some(i) => (&rest[..i], &rest[i..]),
        None => (rest, ""),
    };
    let (host, port) = match host_port.rsplit_once(':') {
        Some((h, p)) if !h.is_empty() => (h.to_string(), p.parse::<u16>().ok()?),
        _ => (host_port.to_string(), 80),
    };
    Some((host, port, path.to_string()))
}

/// Queries a third-party HTTP spam-lookup endpoint (e.g., YourCallYourRule bridge).
/// Fails open (`SpamVerdict::Unknown`) on network error or timeout so real calls never drop.
pub fn query_third_party_spam(
    cfg: &SpamProviderConfig,
    raw_number: &str,
    sim_slot: u8,
) -> SpamCheckResult {
    let number = normalize_number(raw_number);
    let fail_open = || SpamCheckResult {
        number: number.clone(),
        verdict: SpamVerdict::Unknown,
        label: None,
        score: None,
        source: cfg.name.clone(),
    };
    if !cfg.enabled {
        return fail_open();
    }
    let Some((host, port, base_path)) = parse_http_url(&cfg.endpoint_url) else {
        return fail_open();
    };
    let timeout = Duration::from_millis(cfg.timeout_ms.max(50));
    let Ok(mut addrs) = format!("{host}:{port}").to_socket_addrs() else {
        return fail_open();
    };
    let Some(addr) = addrs.next() else {
        return fail_open();
    };
    let Ok(mut stream) = TcpStream::connect_timeout(&addr, timeout) else {
        return fail_open();
    };
    let _ = stream.set_read_timeout(Some(timeout));
    let _ = stream.set_write_timeout(Some(timeout));

    let sep = if base_path.contains('?') { "&" } else { "?" };
    let path = if base_path.is_empty() {
        format!("/v1/check?number={number}&sim={sim_slot}")
    } else {
        format!("{base_path}{sep}number={number}&sim={sim_slot}")
    };

    let mut req = format!(
        "GET {path} HTTP/1.1\r\nHost: {host}:{port}\r\nConnection: close\r\nAccept: application/json\r\n"
    );
    if let Some(tok) = &cfg.api_token {
        req.push_str(&format!("Authorization: Bearer {tok}\r\n"));
    }
    req.push_str("\r\n");

    if stream.write_all(req.as_bytes()).is_err() {
        return fail_open();
    }
    let mut buf = Vec::new();
    if stream.read_to_end(&mut buf).is_err() {
        return fail_open();
    }
    let text = String::from_utf8_lossy(&buf);
    let body = text
        .split_once("\r\n\r\n")
        .or_else(|| text.split_once("\n\n"))
        .map(|(_, b)| b)
        .unwrap_or("");
    let verdict = extract_json_string(body, "verdict")
        .map(|v| SpamVerdict::from_wire(&v))
        .unwrap_or(SpamVerdict::Unknown);
    let label = extract_json_string(body, "label");
    let score = extract_json_u8(body, "score");

    SpamCheckResult {
        number,
        verdict,
        label,
        score,
        source: cfg.name.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;
    use std::thread;

    #[test]
    fn local_filter_whitelist_overrides_block_and_respects_sim_slot() {
        let mut filter = LocalSpamFilter::new(true);
        filter.add_rule(SpamRule {
            id: "r1".to_string(),
            pattern: "+1800*".to_string(),
            verdict: SpamVerdict::Block,
            sim_slot: Some(0),
            label: Some("Telemarketer".to_string()),
        });
        filter.add_rule(SpamRule {
            id: "r2".to_string(),
            pattern: "+18005550199".to_string(),
            verdict: SpamVerdict::Allow,
            sim_slot: None,
            label: Some("Bank Support".to_string()),
        });

        let blocked = filter.check("+1 (800) 555-0100", 0);
        assert_eq!(blocked.verdict, SpamVerdict::Block);
        assert_eq!(blocked.label.as_deref(), Some("Telemarketer"));

        let other_sim = filter.check("+18005550100", 1);
        assert_eq!(other_sim.verdict, SpamVerdict::Unknown);

        let allowed = filter.check("+18005550199", 0);
        assert_eq!(allowed.verdict, SpamVerdict::Allow);
        assert_eq!(allowed.label.as_deref(), Some("Bank Support"));
    }

    #[test]
    fn third_party_yourcallyourrule_query_and_fail_open() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();

        let server = thread::spawn(move || {
            let (mut sock, _) = listener.accept().unwrap();
            let mut buf = [0u8; 1024];
            let n = sock.read(&mut buf).unwrap();
            let req = String::from_utf8_lossy(&buf[..n]);
            assert!(req.contains("/v1/check?number=+15550999&sim=1"));
            assert!(req.contains("Authorization: Bearer ycyr-key"));
            let body = r#"{"verdict":"block","label":"Spam / YourCallYourRule","score":95}"#;
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            sock.write_all(resp.as_bytes()).unwrap();
        });

        let cfg = SpamProviderConfig::your_call_your_rule(
            format!("http://{addr}"),
            Some("ycyr-key".to_string()),
        );
        let res = query_third_party_spam(&cfg, "+1 555-0999", 1);
        assert_eq!(res.verdict, SpamVerdict::Block);
        assert_eq!(res.label.as_deref(), Some("Spam / YourCallYourRule"));
        assert_eq!(res.score, Some(95));
        assert_eq!(res.source, "yourcallyourrule");
        server.join().unwrap();

        // Unreachable endpoint must fail open (Unknown), never block a real call.
        let bad = SpamProviderConfig::your_call_your_rule("http://127.0.0.1:1", None);
        let safe = query_third_party_spam(&bad, "+15550123", 0);
        assert_eq!(safe.verdict, SpamVerdict::Unknown);
    }
}
