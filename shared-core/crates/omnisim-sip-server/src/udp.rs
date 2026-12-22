//! Real loopback/LAN UDP SIP signaling server backed by `LocalSipRegistrar`.
//!
//! Zero external dependencies (`std::net::UdpSocket`). Handles `OPTIONS`,
//! `REGISTER`, `INVITE`, `CANCEL`, and `BYE` datagrams and returns RFC 3261
//! status responses so local multi-device ringing can run without external PBX.

use std::io;
use std::net::{SocketAddr, UdpSocket};
use std::time::Duration;

use crate::registrar::{LocalSipRegistrar, SipError};

/// Lightweight UDP SIP server wrapping `LocalSipRegistrar`.
pub struct UdpSipServer {
    socket: UdpSocket,
    pub registrar: LocalSipRegistrar,
}

impl UdpSipServer {
    pub fn bind(addr: &str, sip_enabled: bool) -> io::Result<Self> {
        let socket = UdpSocket::bind(addr)?;
        socket.set_read_timeout(Some(Duration::from_millis(500)))?;
        Ok(Self {
            socket,
            registrar: LocalSipRegistrar::new(sip_enabled),
        })
    }

    pub fn local_addr(&self) -> io::Result<SocketAddr> {
        self.socket.local_addr()
    }

    /// Processes a single incoming UDP SIP datagram and sends back a response.
    /// Returns `Ok(None)` on read timeout.
    pub fn serve_one(&mut self, now_ms: u64) -> io::Result<Option<(SocketAddr, String)>> {
        let mut buf = [0u8; 4096];
        let (n, peer) = match self.socket.recv_from(&mut buf) {
            Ok(pair) => pair,
            Err(e) if e.kind() == io::ErrorKind::WouldBlock || e.kind() == io::ErrorKind::TimedOut => {
                return Ok(None);
            }
            Err(e) => return Err(e),
        };
        let msg = String::from_utf8_lossy(&buf[..n]);
        let response = self.handle_datagram(&msg, peer, now_ms);
        self.socket.send_to(response.as_bytes(), peer)?;
        Ok(Some((peer, response)))
    }

    pub fn handle_datagram(&mut self, raw: &str, peer: SocketAddr, now_ms: u64) -> String {
        let mut lines = raw.lines();
        let request_line = lines.next().unwrap_or("");
        let method = request_line.split_whitespace().next().unwrap_or("").to_uppercase();

        let mut via = "SIP/2.0/UDP 127.0.0.1:5060".to_string();
        let mut call_id = "unknown".to_string();
        let mut from = "<sip:unknown@local>".to_string();
        let mut to = "<sip:sim0@local>".to_string();
        let mut cseq = format!("1 {method}");
        let mut contact = format!("sip:device@{peer}");
        let mut expires: u32 = 300;

        for line in lines {
            if line.trim().is_empty() {
                break;
            }
            if let Some((k, v)) = line.split_once(':') {
                let key = k.trim().to_ascii_lowercase();
                let val = v.trim();
                match key.as_str() {
                    "via" => via = val.to_string(),
                    "call-id" => call_id = val.to_string(),
                    "from" => from = val.to_string(),
                    "to" => to = val.to_string(),
                    "cseq" => cseq = val.to_string(),
                    "contact" => contact = val.trim_matches(|c| c == '<' || c == '>').to_string(),
                    "expires" => expires = val.parse::<u32>().unwrap_or(300),
                    _ => {}
                }
            }
        }

        if !self.registrar.is_enabled() {
            return format_response(503, "Service Unavailable", &via, &from, &to, &call_id, &cseq);
        }

        match method.as_str() {
            "OPTIONS" => format_response(200, "OK", &via, &from, &to, &call_id, &cseq),
            "REGISTER" => {
                let aor = extract_uri(&to);
                let device_id = format!("{peer}");
                match self
                    .registrar
                    .register(&aor, 0, &device_id, &contact, expires, now_ms)
                {
                    Ok(()) => format_response(200, "OK", &via, &from, &to, &call_id, &cseq),
                    Err(SipError::Disabled) => {
                        format_response(503, "Service Unavailable", &via, &from, &to, &call_id, &cseq)
                    }
                    Err(_) => {
                        format_response(400, "Bad Request", &via, &from, &to, &call_id, &cseq)
                    }
                }
            }
            "INVITE" => {
                let aor = extract_uri(&to);
                match self.registrar.fork_incoming_invite(&aor, &call_id, &from) {
                    Ok(legs) if !legs.is_empty() => {
                        format_response(180, "Ringing", &via, &from, &to, &call_id, &cseq)
                    }
                    Ok(_) => format_response(480, "Temporarily Unavailable", &via, &from, &to, &call_id, &cseq),
                    Err(_) => format_response(503, "Service Unavailable", &via, &from, &to, &call_id, &cseq),
                }
            }
            "CANCEL" | "BYE" => format_response(200, "OK", &via, &from, &to, &call_id, &cseq),
            _ => format_response(405, "Method Not Allowed", &via, &from, &to, &call_id, &cseq),
        }
    }
}

fn extract_uri(header_val: &str) -> String {
    let trimmed = header_val.trim();
    if let (Some(s), Some(e)) = (trimmed.find('<'), trimmed.find('>')) {
        if s < e {
            return trimmed[s + 1..e].to_string();
        }
    }
    trimmed.to_string()
}

fn format_response(
    code: u16,
    reason: &str,
    via: &str,
    from: &str,
    to: &str,
    call_id: &str,
    cseq: &str,
) -> String {
    format!(
        "SIP/2.0 {code} {reason}\r\nVia: {via}\r\nFrom: {from}\r\nTo: {to}\r\nCall-ID: {call_id}\r\nCSeq: {cseq}\r\nContent-Length: 0\r\n\r\n"
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;

    #[test]
    fn udp_sip_server_handles_register_and_invite_over_loopback() {
        let mut server = UdpSipServer::bind("127.0.0.1:0", true).unwrap();
        let addr = server.local_addr().unwrap();

        let client = UdpSocket::bind("127.0.0.1:0").unwrap();
        client.set_read_timeout(Some(Duration::from_secs(2))).unwrap();

        let handle = thread::spawn(move || {
            server.serve_one(1_000).unwrap();
            server.serve_one(2_000).unwrap();
            server.registrations_count()
        });

        let reg = "REGISTER sip:sim0@home.local SIP/2.0\r\nVia: SIP/2.0/UDP 127.0.0.1:5061\r\nFrom: <sip:iphone@home.local>\r\nTo: <sip:sim0@home.local>\r\nCall-ID: reg-1\r\nCSeq: 1 REGISTER\r\nContact: <sip:iphone@127.0.0.1:5061>\r\nExpires: 120\r\n\r\n";
        client.send_to(reg.as_bytes(), addr).unwrap();
        let mut buf = [0u8; 1024];
        let (n, _) = client.recv_from(&mut buf).unwrap();
        assert!(String::from_utf8_lossy(&buf[..n]).starts_with("SIP/2.0 200 OK"));

        let inv = "INVITE sip:sim0@home.local SIP/2.0\r\nVia: SIP/2.0/UDP 127.0.0.1:5062\r\nFrom: <sip:alice@pstn>\r\nTo: <sip:sim0@home.local>\r\nCall-ID: call-1\r\nCSeq: 1 INVITE\r\n\r\n";
        client.send_to(inv.as_bytes(), addr).unwrap();
        let (n2, _) = client.recv_from(&mut buf).unwrap();
        assert!(String::from_utf8_lossy(&buf[..n2]).starts_with("SIP/2.0 180 Ringing"));

        assert_eq!(handle.join().unwrap(), 1);
    }

    impl UdpSipServer {
        fn registrations_count(&self) -> usize {
            self.registrar.registrations_for("sip:sim0@home.local").len()
        }
    }
}
