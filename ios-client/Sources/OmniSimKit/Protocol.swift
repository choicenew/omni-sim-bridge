import Foundation

public enum TransportKind: String, Codable, CaseIterable {
    case ble
    case vowlan
    case relay
    case sip
}

public struct Envelope: Codable, Equatable {
    public let v: Int
    public let id: String
    public let type: String
    public let ts: Int64
    public let transport: TransportKind
    public let callId: String?
    public let generation: Int?
    public let simSlot: Int?
    public let payload: [String: String]

    public init(
        v: Int = 1,
        id: String,
        type: String,
        ts: Int64 = Int64(Date().timeIntervalSince1970 * 1000),
        transport: TransportKind,
        callId: String? = nil,
        generation: Int? = nil,
        simSlot: Int? = nil,
        payload: [String: String] = [:]
    ) {
        self.v = v
        self.id = id
        self.type = type
        self.ts = ts
        self.transport = transport
        self.callId = callId
        self.generation = generation
        self.simSlot = simSlot
        self.payload = payload
    }
}

public struct PinnedCall: Equatable {
    public let callId: String
    public let generation: Int
    public let transport: TransportKind
    public let simSlot: Int
}

public final class CallTransportRouter {
    private var activeCalls: [String: PinnedCall] = [:]

    public init() {}

    @discardableResult
    public func pin(callId: String, generation: Int, transport: TransportKind, simSlot: Int = 0) -> PinnedCall? {
        if let existing = activeCalls[callId] {
            return (existing.generation == generation && existing.transport == transport) ? existing : nil
        }
        let pinned = PinnedCall(callId: callId, generation: generation, transport: transport, simSlot: simSlot)
        activeCalls[callId] = pinned
        return pinned
    }

    public func validate(_ envelope: Envelope) -> Bool {
        guard let callId = envelope.callId, let pinned = activeCalls[callId] else {
            return true
        }
        guard let gen = envelope.generation else { return false }
        return pinned.transport == envelope.transport && pinned.generation == gen
    }

    public func release(callId: String) {
        activeCalls.removeValue(forKey: callId)
    }
}
