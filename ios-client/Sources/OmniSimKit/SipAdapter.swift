// OmniSIM Bridge Source-Available Noncommercial License — Copyright (c) 2026 choicenew. All rights reserved.

import Foundation

/// Represents a simplified SIP request/response message mapped to/from an OmniSIM `Envelope`.
public struct SipMessage: Codable, Equatable {
    public let method: String
    public let requestUri: String
    public let headers: [String: String]
    public let body: String

    public init(
        method: String,
        requestUri: String,
        headers: [String: String],
        body: String = ""
    ) {
        self.method = method
        self.requestUri = requestUri
        self.headers = headers
        self.body = body
    }
}

/// Maps OmniSIM unified control envelopes to standard SIP requests and vice versa.
/// Matches `core-kotlin/SipBridge.kt`.
public final class SipAdapter {
    public let domain: String
    public let localUser: String

    public init(domain: String, localUser: String) {
        self.domain = domain
        self.localUser = localUser
    }

    public func toSip(_ envelope: Envelope) -> SipMessage? {
        let number = envelope.payload["number"] ?? envelope.payload["to"] ?? ""
        let uri = "sip:\(number)@\(domain)"
        var headers: [String: String] = [
            "From": "<sip:\(localUser)@\(domain)>",
            "To": "<\(uri)>",
            "Call-ID": envelope.callId ?? envelope.id,
            "X-OmniSIM-Slot": String(envelope.simSlot ?? 0),
            "X-OmniSIM-Gen": String(envelope.generation ?? 0)
        ]

        switch envelope.type {
        case "call.dial":
            headers["Content-Type"] = "application/sdp"
            return SipMessage(method: "INVITE", requestUri: uri, headers: headers)
        case "call.hangup":
            return SipMessage(method: "BYE", requestUri: uri, headers: headers)
        case "call.dtmf":
            guard let digit = envelope.payload["digit"] else { return nil }
            headers["Content-Type"] = "application/dtmf-relay"
            return SipMessage(
                method: "INFO",
                requestUri: uri,
                headers: headers,
                body: "Signal=\(digit)\r\nDuration=160\r\n"
            )
        case "sms.send":
            headers["Content-Type"] = "text/plain; charset=utf-8"
            return SipMessage(
                method: "MESSAGE",
                requestUri: uri,
                headers: headers,
                body: envelope.payload["body"] ?? ""
            )
        default:
            return nil
        }
    }

    public func fromSip(_ message: SipMessage, nowMs: Int64 = Int64(Date().timeIntervalSince1970 * 1000)) -> Envelope? {
        guard let callId = message.headers["Call-ID"] else { return nil }
        let simSlot = message.headers["X-OmniSIM-Slot"].flatMap { Int($0) } ?? 0
        let gen = message.headers["X-OmniSIM-Gen"].flatMap { Int($0) } ?? 0
        let from = message.headers["From"] ?? ""

        switch message.method.uppercased() {
        case "INVITE":
            return Envelope(
                id: "sip-\(nowMs)",
                type: "call.incoming",
                ts: nowMs,
                transport: .sip,
                callId: callId,
                generation: gen,
                simSlot: simSlot,
                payload: ["from": from]
            )
        case "BYE", "CANCEL":
            return Envelope(
                id: "sip-\(nowMs)",
                type: "call.hangup",
                ts: nowMs,
                transport: .sip,
                callId: callId,
                generation: gen,
                simSlot: simSlot
            )
        case "MESSAGE":
            return Envelope(
                id: "sip-\(nowMs)",
                type: "sms.incoming",
                ts: nowMs,
                transport: .sip,
                callId: callId,
                simSlot: simSlot,
                payload: ["from": from, "body": message.body]
            )
        default:
            return nil
        }
    }
}
