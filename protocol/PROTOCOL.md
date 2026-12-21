# OmniSIM Unified Protocol v1

All transports (`ble`, `vowlan`, `relay`, `sip`) share a single logical control envelope defined in [`schema/envelope.json`](schema/envelope.json).

## 1. Pairing & Session Security
- Pairing uses a one-time QR payload containing the Android device's P-256 public key (SPKI) and a short-lived token.
- Each session performs ECDH (P-256) key agreement followed by HKDF-SHA256 to derive a 256-bit AES-GCM session key.
- Every encrypted frame carries a 12-byte nonce (`senderSalt[4] || counter[8]`) and 16-byte authentication tag.

## 2. Per-Call Transport Pinning
- When a call starts (`call.dial` or `call.incoming`), the router assigns a `callId`, monotonically increasing `generation`, and `transport` (`ble` | `vowlan` | `relay` | `sip`).
- Control messages for that `callId` from a different transport or stale `generation` are rejected.
- On brief drops (≤ 3s), recovery is allowed only for the same `callId` and `generation`.

## 3. Audio Codecs
| Transport | Default Codec | Frame Size | Sample Rate |
| --- | --- | --- | --- |
| `ble` | Opus (or G.711 μ-law fallback) | 20 ms | 16 kHz / 8 kHz |
| `vowlan` | PCM16 / Opus | 20 ms | 16 kHz |
| `relay` | Opus | 20 ms | 16 kHz |
| `sip` | PCMU (G.711 μ-law) / Opus | 20 ms | 8 kHz / 48 kHz |

## 4. SIP Mapping
| OmniSIM Event | SIP Method |
| --- | --- |
| `call.dial` | `INVITE` (with SDP) |
| `call.incoming` | Incoming `INVITE` |
| `call.answer` | `200 OK` |
| `call.hangup` | `BYE` / `CANCEL` |
| `call.dtmf` | `INFO` (`application/dtmf-relay`) |
| `sms.send` / `sms.incoming` | `MESSAGE` (`text/plain; charset=utf-8`) |
