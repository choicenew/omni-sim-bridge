// SPDX-License-Identifier: MIT
// Copyright (c) 2026 OmniSIM Bridge Contributors

import Foundation

/// Capability flags returned by `getCapabilities` on `MethodChannel("io.omnisim/bridge")`.
public struct OmniSimCapabilities: Codable, Equatable {
    public let supportsNativeCallKit: Bool
    public let supportsShizukuAudio: Bool
    public let supportsBle: Bool
    public let supportsVoWlan: Bool
    public let supportsRelay: Bool
    public let supportsSip: Bool

    public init(
        supportsNativeCallKit: Bool = true,
        supportsShizukuAudio: Bool = false,
        supportsBle: Bool = true,
        supportsVoWlan: Bool = true,
        supportsRelay: Bool = true,
        supportsSip: Bool = true
    ) {
        self.supportsNativeCallKit = supportsNativeCallKit
        self.supportsShizukuAudio = supportsShizukuAudio
        self.supportsBle = supportsBle
        self.supportsVoWlan = supportsVoWlan
        self.supportsRelay = supportsRelay
        self.supportsSip = supportsSip
    }

    public var dictionary: [String: Bool] {
        [
            "supportsNativeCallKit": supportsNativeCallKit,
            "supportsShizukuAudio": supportsShizukuAudio,
            "supportsBle": supportsBle,
            "supportsVoWlan": supportsVoWlan,
            "supportsRelay": supportsRelay,
            "supportsSip": supportsSip
        ]
    }
}

/// Decoupled host protocol backed on iOS by Tether's native CallKit implementation:
/// - `ios/Tether/Calls/CallController.swift`
/// - `ios/Tether/Audio/CallAudio.swift`
/// - `ios/Tether/App/CallIntents.swift`
public protocol OmniSimCallKitHost: AnyObject {
    func dial(number: String, simSlot: Int, transport: String) -> Bool
    func answer(callId: String) -> Bool
    func hangup(callId: String) -> Bool
    func setMuted(callId: String, muted: Bool) -> Bool
    func sendDtmf(callId: String, digit: String) -> Bool
    func sendSms(to: String, body: String, simSlot: Int) -> Bool
    func setTransport(transport: String) -> Bool
    func capabilities() -> OmniSimCapabilities
}

public extension OmniSimCallKitHost {
    func capabilities() -> OmniSimCapabilities {
        OmniSimCapabilities()
    }
}

/// Result callback matching Flutter's `FlutterResult` without requiring a compile-time
/// dependency on Flutter.framework.
public enum OmniSimMethodResponse: Equatable {
    case success(Bool)
    case capabilities(OmniSimCapabilities)
    case error(code: String, message: String)
    case notImplemented
}

/// Thin Swift handler implementing the `io.omnisim/bridge` MethodChannel contract.
public final class OmniSimMethodChannel {
    public static let channelName = "io.omnisim/bridge"

    private let host: OmniSimCallKitHost

    public init(host: OmniSimCallKitHost) {
        self.host = host
    }

    public func handle(method: String, arguments: [String: Any]?) -> OmniSimMethodResponse {
        let args = arguments ?? [:]
        switch method {
        case "dial":
            guard let number = args["number"] as? String else {
                return .error(code: "INVALID_ARGS", message: "Missing 'number'")
            }
            let simSlot = (args["simSlot"] as? Int) ?? 0
            let transport = (args["transport"] as? String) ?? "vowlan"
            return .success(host.dial(number: number, simSlot: simSlot, transport: transport))

        case "answer":
            guard let callId = args["callId"] as? String else {
                return .error(code: "INVALID_ARGS", message: "Missing 'callId'")
            }
            return .success(host.answer(callId: callId))

        case "hangup":
            guard let callId = args["callId"] as? String else {
                return .error(code: "INVALID_ARGS", message: "Missing 'callId'")
            }
            return .success(host.hangup(callId: callId))

        case "setMuted":
            guard let callId = args["callId"] as? String else {
                return .error(code: "INVALID_ARGS", message: "Missing 'callId'")
            }
            let muted = (args["muted"] as? Bool) ?? false
            return .success(host.setMuted(callId: callId, muted: muted))

        case "sendDtmf":
            guard let callId = args["callId"] as? String else {
                return .error(code: "INVALID_ARGS", message: "Missing 'callId'")
            }
            guard let digit = args["digit"] as? String else {
                return .error(code: "INVALID_ARGS", message: "Missing 'digit'")
            }
            return .success(host.sendDtmf(callId: callId, digit: digit))

        case "sendSms":
            guard let to = args["to"] as? String else {
                return .error(code: "INVALID_ARGS", message: "Missing 'to'")
            }
            let body = (args["body"] as? String) ?? ""
            let simSlot = (args["simSlot"] as? Int) ?? 0
            return .success(host.sendSms(to: to, body: body, simSlot: simSlot))

        case "setTransport":
            guard let transport = args["transport"] as? String else {
                return .error(code: "INVALID_ARGS", message: "Missing 'transport'")
            }
            return .success(host.setTransport(transport: transport))

        case "getCapabilities":
            return .capabilities(host.capabilities())

        default:
            return .notImplemented
        }
    }
}
