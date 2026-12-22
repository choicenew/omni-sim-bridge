//! Real HTTP/1.1 client executor for on-device VPN WebUI / controller APIs
//! (Clash/mihomo, V2Ray/Xray/v2rayA, custom WebUI) using only `std::net::TcpStream`.

use std::io::{Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::time::Duration;

use crate::{VpnError, VpnHttpRequest};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VpnHttpResponse {
    pub status_code: u16,
    pub body: String,
}

impl VpnHttpResponse {
    pub fn is_success(&self) -> bool {
        (200..300).contains(&self.status_code)
    }
}

/// Parses an `http://host[:port]/path` URL into `(host, port, path)`.
/// Note: `https://` is rejected here because zero-dependency `TcpStream` speaks
/// plain HTTP (use a platform TLS client or reverse proxy for HTTPS endpoints).
pub fn parse_http_target(url: &str) -> Result<(String, u16, String), VpnError> {
    let rest = url
        .strip_prefix("http://")
        .ok_or_else(|| VpnError::InvalidUrl(url.to_string()))?;
    let (host_port, path) = match rest.find('/') {
        Some(idx) => (&rest[..idx], &rest[idx..]),
        None => (rest, "/"),
    };
    if host_port.is_empty() {
        return Err(VpnError::InvalidUrl(url.to_string()));
    }
    let (host, port) = match host_port.rsplit_once(':') {
        Some((h, p)) if !h.is_empty() => {
            let parsed = p
                .parse::<u16>()
                .map_err(|_| VpnError::InvalidUrl(url.to_string()))?;
            (h.to_string(), parsed)
        }
        _ => (host_port.to_string(), 80),
    };
    Ok((host, port, path.to_string()))
}

/// Executes a `VpnHttpRequest` over a real TCP socket with connect/read/write timeouts.
pub fn execute_vpn_request(
    req: &VpnHttpRequest,
    timeout: Duration,
) -> Result<VpnHttpResponse, VpnError> {
    let (host, port, path) = parse_http_target(&req.url)?;
    let addr = format!("{host}:{port}")
        .to_socket_addrs()
        .map_err(|e| VpnError::InvalidUrl(format!("resolve failed: {e}")))?
        .next()
        .ok_or_else(|| VpnError::InvalidUrl(format!("no address for {host}:{port}")))?;

    let mut stream = TcpStream::connect_timeout(&addr, timeout)
        .map_err(|e| VpnError::InvalidUrl(format!("connect failed: {e}")))?;
    let _ = stream.set_read_timeout(Some(timeout));
    let _ = stream.set_write_timeout(Some(timeout));

    let body = req.body_json.as_deref().unwrap_or("");
    let mut raw = format!(
        "{} {} HTTP/1.1\r\nHost: {}:{}\r\nConnection: close\r\n",
        req.method, path, host, port
    );
    if let Some(auth) = &req.authorization {
        raw.push_str(&format!("Authorization: {auth}\r\n"));
    }
    if !body.is_empty() {
        raw.push_str(&format!(
            "Content-Type: application/json\r\nContent-Length: {}\r\n",
            body.len()
        ));
    }
    raw.push_str("\r\n");
    raw.push_str(body);

    stream
        .write_all(raw.as_bytes())
        .map_err(|e| VpnError::InvalidUrl(format!("write failed: {e}")))?;

    let mut resp_bytes = Vec::new();
    stream
        .read_to_end(&mut resp_bytes)
        .map_err(|e| VpnError::InvalidUrl(format!("read failed: {e}")))?;
    let resp_str = String::from_utf8_lossy(&resp_bytes);

    let (head, resp_body) = resp_str
        .split_once("\r\n\r\n")
        .or_else(|| resp_str.split_once("\n\n"))
        .unwrap_or((resp_str.as_ref(), ""));
    let status_line = head.lines().next().unwrap_or("");
    let status_code = status_line
        .split_whitespace()
        .nth(1)
        .and_then(|s| s.parse::<u16>().ok())
        .unwrap_or(0);

    Ok(VpnHttpResponse {
        status_code,
        body: resp_body.to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{build_select_proxy_request, build_version_request, VpnBackend, VpnEndpoint};
    use std::net::TcpListener;
    use std::thread;

    #[test]
    fn executes_real_http_requests_against_mock_clash_controller() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();

        let server = thread::spawn(move || {
            for idx in 0..2 {
                let (mut sock, _) = listener.accept().unwrap();
                let mut buf = [0u8; 2048];
                let n = sock.read(&mut buf).unwrap();
                let req_text = String::from_utf8_lossy(&buf[..n]);
                let resp = if idx == 0 {
                    assert!(req_text.starts_with("GET /version HTTP/1.1"));
                    assert!(req_text.contains("Authorization: Bearer clash-test-key"));
                    "HTTP/1.1 200 OK\r\nContent-Length: 21\r\nConnection: close\r\n\r\n{\"version\":\"v1.18.0\"}"
                } else {
                    assert!(req_text.starts_with("PUT /proxies/PROXY HTTP/1.1"));
                    assert!(req_text.contains(r#"{"name":"JP-01"}"#));
                    "HTTP/1.1 204 No Content\r\nConnection: close\r\n\r\n"
                };
                sock.write_all(resp.as_bytes()).unwrap();
            }
        });

        let ep = VpnEndpoint::new(
            VpnBackend::ClashMihomo,
            format!("http://{}", addr),
            None,
            Some("clash-test-key".to_string()),
            true,
        )
        .unwrap();

        let ver_resp = execute_vpn_request(&build_version_request(&ep), Duration::from_secs(2))
            .unwrap();
        assert_eq!(ver_resp.status_code, 200);
        assert!(ver_resp.is_success());
        assert!(ver_resp.body.contains("v1.18.0"));

        let sel_resp = execute_vpn_request(
            &build_select_proxy_request(&ep, "PROXY", "JP-01").unwrap(),
            Duration::from_secs(2),
        )
        .unwrap();
        assert_eq!(sel_resp.status_code, 204);
        assert!(sel_resp.is_success());

        server.join().unwrap();
    }
}
