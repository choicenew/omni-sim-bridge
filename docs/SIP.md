# OmniSIM Bridge SIP / SDP Integration Guide

OmniSIM Bridge exposes Android dual-SIM voice and SMS over standard SIP/SDP via `SipBridge` (`core-kotlin`) and `SipAdapter` (`ios-client`).

## 1. Event-to-SIP Method Mapping

| OmniSIM Event | SIP Method | Content-Type / Notes |
| --- | --- | --- |
| Registration | `REGISTER` | Contact & Digest auth |
| `call.dial` | `INVITE` | Includes SDP offer (`PCMU/8000` or `opus/48000`) |
| `call.incoming` | Incoming `INVITE` | Includes SDP offer + dual-SIM headers |
| `call.answer` | `200 OK` | Includes SDP answer |
| `call.hangup` | `BYE` / `CANCEL` | `CANCEL` if unanswered, `BYE` once established |
| `call.dtmf` | `INFO` | `application/dtmf-relay` (`Signal=<digit>\r\nDuration=160`) |
| `sms.send` / `sms.incoming` | `MESSAGE` | `text/plain; charset=utf-8` |

## 2. Custom Dual-SIM & Pinning Headers

OmniSIM attaches two extension headers to `INVITE` and `MESSAGE` requests so PBXs and softphones can route and audit dual-SIM traffic reliably:

| Header | Example | Meaning |
| --- | --- | --- |
| `X-OmniSIM-Slot` | `0` or `1` | Physical/eSIM slot index on the Android holder |
| `X-OmniSIM-Gen` | `4` | Monotonic call generation used for transport pinning |

When placing an outbound call from a PBX/softphone through OmniSIM, include `X-OmniSIM-Slot: 0` (or `1`) to select the SIM slot. If omitted, OmniSIM uses the device's default voice/SMS subscription.

## 3. SDP Codecs

| Codec | RTP Payload Type | Clock Rate | Default Use |
| --- | --- | --- | --- |
| `PCMU` (G.711 μ-law) | `0` | `8000` Hz | Maximum PBX/PSTN compatibility |
| `opus` | `111` (dynamic) | `48000` Hz | Wideband audio over VoWLAN / Relay |

Example SDP offer body:

```sdp
v=0
o=- 1700000001 1 IN IP4 192.168.1.50
s=OmniSIM
c=IN IP4 192.168.1.50
t=0 0
m=audio 40000 RTP/AVP 0 111
a=rtpmap:0 PCMU/8000
a=rtpmap:111 opus/48000/2
a=sendrecv
```

## 4. DTMF Handling

OmniSIM emits and accepts DTMF digits using SIP `INFO` with `Content-Type: application/dtmf-relay`:

```sip
INFO sip:+15550100@pbx.example.com SIP/2.0
Call-ID: omni-call-42@192.168.1.50
CSeq: 3 INFO
Content-Type: application/dtmf-relay
Content-Length: 26

Signal=5
Duration=160
```

Supported digits: `0`–`9`, `*`, `#`, `A`–`D`.

## 5. SMS over SIP `MESSAGE`

Incoming and outbound SMS messages map to stateless SIP `MESSAGE` requests:

```sip
MESSAGE sip:softphone@pbx.example.com SIP/2.0
From: <sip:+15550199@omnisim.local>
To: <sip:softphone@pbx.example.com>
X-OmniSIM-Slot: 1
Content-Type: text/plain; charset=utf-8
Content-Length: 24

Your login code is 48291
```

## 6. Asterisk (chan_pjsip) Example

```ini
[omnisim-trunk]
type=endpoint
context=from-omnisim
disallow=all
allow=ulaw
allow=opus
auth=omnisim-auth
aors=omnisim-aor
direct_media=no

[omnisim-auth]
type=auth
auth_type=userpass
username=omnisim
password=CHANGE_ME

[omnisim-aor]
type=aor
max_contacts=2
remove_existing=yes
```

Dialplan snippet to read `X-OmniSIM-Slot`:

```ini
[from-omnisim]
exten => _X.,1,NoOp(Incoming OmniSIM call on slot ${PJSIP_HEADER(read,X-OmniSIM-Slot)})
 same => n,Dial(PJSIP/1001,30)
 same => n,Hangup()
```

## 7. FreeSWITCH Example

Add a SIP profile gateway or directory user (`1000.xml`) with `ulaw` and `opus` enabled. In the dialplan, inspect `${sip_h_X-OmniSIM-Slot}` and `${sip_h_X-OmniSIM-Gen}` to route calls or apply per-slot Caller ID policies.
