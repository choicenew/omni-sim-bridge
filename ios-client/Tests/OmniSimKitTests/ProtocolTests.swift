// OmniSIM Bridge Source-Available Noncommercial License — Copyright (c) 2026 choicenew. All rights reserved.

import XCTest
@testable import OmniSimKit

final class ProtocolTests: XCTestCase {
    func testEnvelopeRoundTripEncoding() throws {
        let original = Envelope(
            v: 1,
            id: "env-001",
            type: "call.dial",
            ts: 1_700_000_000_000,
            transport: .vowlan,
            callId: "call-42",
            generation: 2,
            simSlot: 1,
            payload: ["number": "+15551234567"]
        )

        let data = try JSONEncoder().encode(original)
        let decoded = try JSONDecoder().decode(Envelope.self, from: data)
        XCTAssertEqual(decoded, original)
    }

    func testCallTransportRouterPinningAndValidation() {
        let router = CallTransportRouter()

        let pinned = router.pin(callId: "call-1", generation: 1, transport: .ble, simSlot: 0)
        XCTAssertNotNil(pinned)
        XCTAssertEqual(pinned?.transport, .ble)

        // Same call/gen/transport is idempotent
        XCTAssertNotNil(router.pin(callId: "call-1", generation: 1, transport: .ble, simSlot: 0))

        // Different transport for the same active call is rejected
        XCTAssertNil(router.pin(callId: "call-1", generation: 1, transport: .relay, simSlot: 0))

        // Matching envelope validates
        let validEnv = Envelope(id: "e1", type: "call.audio", transport: .ble, callId: "call-1", generation: 1)
        XCTAssertTrue(router.validate(validEnv))

        // Wrong transport fails validation
        let wrongTransport = Envelope(id: "e2", type: "call.audio", transport: .vowlan, callId: "call-1", generation: 1)
        XCTAssertFalse(router.validate(wrongTransport))

        // Missing generation fails validation
        let missingGen = Envelope(id: "e3", type: "call.audio", transport: .ble, callId: "call-1", generation: nil)
        XCTAssertFalse(router.validate(missingGen))

        // Releasing allows re-pinning on a new transport/generation
        router.release(callId: "call-1")
        XCTAssertNotNil(router.pin(callId: "call-1", generation: 2, transport: .sip, simSlot: 1))
    }

    func testSipAdapterToSipAndFromSip() {
        let adapter = SipAdapter(domain: "pbx.local", localUser: "1001")

        let dial = Envelope(
            id: "env-dial",
            type: "call.dial",
            ts: 1000,
            transport: .sip,
            callId: "sip-call-9",
            generation: 3,
            simSlot: 1,
            payload: ["number": "+15550001111"]
        )
        let invite = adapter.toSip(dial)
        XCTAssertEqual(invite?.method, "INVITE")
        XCTAssertEqual(invite?.requestUri, "sip:+15550001111@pbx.local")
        XCTAssertEqual(invite?.headers["Call-ID"], "sip-call-9")
        XCTAssertEqual(invite?.headers["X-OmniSIM-Slot"], "1")
        XCTAssertEqual(invite?.headers["X-OmniSIM-Gen"], "3")
        XCTAssertEqual(invite?.headers["Content-Type"], "application/sdp")

        let dtmf = Envelope(
            id: "env-dtmf",
            type: "call.dtmf",
            transport: .sip,
            callId: "sip-call-9",
            payload: ["number": "+15550001111", "digit": "5"]
        )
        let info = adapter.toSip(dtmf)
        XCTAssertEqual(info?.method, "INFO")
        XCTAssertEqual(info?.body, "Signal=5\r\nDuration=160\r\n")

        let incomingSip = SipMessage(
            method: "INVITE",
            requestUri: "sip:1001@pbx.local",
            headers: [
                "From": "<sip:+15559998888@pbx.local>",
                "Call-ID": "incoming-1",
                "X-OmniSIM-Slot": "0",
                "X-OmniSIM-Gen": "1"
            ]
        )
        let incomingEnv = adapter.fromSip(incomingSip, nowMs: 2000)
        XCTAssertEqual(incomingEnv?.type, "call.incoming")
        XCTAssertEqual(incomingEnv?.transport, .sip)
        XCTAssertEqual(incomingEnv?.callId, "incoming-1")
        XCTAssertEqual(incomingEnv?.payload["from"], "<sip:+15559998888@pbx.local>")
    }

    func testPushWakePayloadToEnvelope() {
        let wake = PushWakePayload(
            id: "push-1",
            callId: "call-wake-1",
            generation: 1,
            simSlot: 0,
            from: "+15552223333",
            displayName: "Alice"
        )
        let env = wake.toEnvelope(ts: 5000)
        XCTAssertEqual(env.type, "call.incoming")
        XCTAssertEqual(env.transport, .relay)
        XCTAssertEqual(env.callId, "call-wake-1")
        XCTAssertEqual(env.payload["from"], "+15552223333")
        XCTAssertEqual(env.payload["displayName"], "Alice")
    }
}
