// OmniSIM Bridge Source-Available Noncommercial License — Copyright (c) 2026 choicenew. All rights reserved.

import Foundation

/// Audio route selection options for active OmniSIM calls.
public enum OmniSimAudioRoute: String, Codable, CaseIterable {
    case earpiece
    case speaker
    case bluetooth
    case wiredHeadset
}

/// Delegate callbacks emitted when the user interacts with the native CallKit UI.
public protocol CallKitManagerDelegate: AnyObject {
    func callKitDidAnswer(callId: String, uuid: UUID)
    func callKitDidEnd(callId: String, uuid: UUID)
    func callKitDidStart(callId: String, uuid: UUID, handle: String)
    func callKitDidSetMuted(callId: String, isMuted: Bool)
    func callKitDidSendDTMF(callId: String, digits: String)
    func callKitDidChangeAudioRoute(route: OmniSimAudioRoute)
}

#if canImport(CallKit) && !os(macOS) && !os(tvOS)
import CallKit
#if canImport(AVFoundation)
import AVFoundation
#endif

/// Native iOS CallKit abstraction for OmniSIM bridged calls.
public final class CallKitManager: NSObject {
    public weak var delegate: CallKitManagerDelegate?

    private let provider: CXProvider
    private let callController = CXCallController()
    private var uuidToCallId: [UUID: String] = [:]
    private var callIdToUUID: [String: UUID] = [:]

    public init(localizedName: String = "OmniSIM", supportsVideo: Bool = false) {
        let config = CXProviderConfiguration(localizedName: localizedName)
        config.supportsVideo = supportsVideo
        config.maximumCallsPerCallGroup = 1
        config.maximumCallGroups = 2
        config.supportedHandleTypes = [.phoneNumber, .generic]
        self.provider = CXProvider(configuration: config)
        super.init()
        self.provider.setDelegate(self, queue: .main)
    }

    /// Reports an incoming call to CallKit (must be called immediately from PushKit callbacks on iOS).
    public func reportIncomingCall(
        callId: String,
        handle: String,
        displayName: String? = nil,
        uuid: UUID = UUID(),
        completion: ((Error?) -> Void)? = nil
    ) {
        uuidToCallId[uuid] = callId
        callIdToUUID[callId] = uuid

        let update = CXCallUpdate()
        update.remoteHandle = CXHandle(type: .phoneNumber, value: handle)
        update.localizedCallerName = displayName ?? handle
        update.hasVideo = false
        update.supportsDTMF = true
        update.supportsHolding = true
        update.supportsGrouping = false
        update.supportsUngrouping = false

        provider.reportNewIncomingCall(with: uuid, update: update) { error in
            completion?(error)
        }
    }

    /// Starts an outgoing call via CallKit.
    public func startCall(
        callId: String,
        handle: String,
        uuid: UUID = UUID(),
        completion: ((Error?) -> Void)? = nil
    ) {
        uuidToCallId[uuid] = callId
        callIdToUUID[callId] = uuid

        let cxHandle = CXHandle(type: .phoneNumber, value: handle)
        let action = CXStartCallAction(call: uuid, handle: cxHandle)
        let transaction = CXTransaction(action: action)
        callController.request(transaction) { error in
            completion?(error)
        }
    }

    /// Ends an active call via CallKit.
    public func endCall(callId: String, completion: ((Error?) -> Void)? = nil) {
        guard let uuid = callIdToUUID[callId] else {
            completion?(nil)
            return
        }
        let action = CXEndCallAction(call: uuid)
        let transaction = CXTransaction(action: action)
        callController.request(transaction) { error in
            completion?(error)
        }
    }

    /// Toggles mute state for an active call.
    public func mute(callId: String, isMuted: Bool, completion: ((Error?) -> Void)? = nil) {
        guard let uuid = callIdToUUID[callId] else {
            completion?(nil)
            return
        }
        let action = CXSetMutedCallAction(call: uuid, muted: isMuted)
        let transaction = CXTransaction(action: action)
        callController.request(transaction) { error in
            completion?(error)
        }
    }

    /// Sends DTMF digits on an active call.
    public func sendDTMF(callId: String, digits: String, completion: ((Error?) -> Void)? = nil) {
        guard let uuid = callIdToUUID[callId] else {
            completion?(nil)
            return
        }
        let action = CXPlayDTMFCallAction(call: uuid, digits: digits, type: .singleTone)
        let transaction = CXTransaction(action: action)
        callController.request(transaction) { error in
            completion?(error)
        }
    }

    /// Configures the preferred audio output route.
    public func setAudioRoute(_ route: OmniSimAudioRoute) throws {
        #if canImport(AVFoundation) && os(iOS)
        let session = AVAudioSession.sharedInstance()
        switch route {
        case .speaker:
            try session.overrideOutputAudioPort(.speaker)
        case .earpiece, .bluetooth, .wiredHeadset:
            try session.overrideOutputAudioPort(.none)
        }
        #endif
        delegate?.callKitDidChangeAudioRoute(route: route)
    }

    /// Removes internal UUID tracking once a call finishes.
    public func reportCallEnded(callId: String, reason: CXCallEndedReason = .remoteEnded) {
        guard let uuid = callIdToUUID.removeValue(forKey: callId) else { return }
        uuidToCallId.removeValue(forKey: uuid)
        provider.reportCall(with: uuid, endedAt: Date(), reason: reason)
    }
}

extension CallKitManager: CXProviderDelegate {
    public func providerDidReset(_ provider: CXProvider) {
        uuidToCallId.removeAll()
        callIdToUUID.removeAll()
    }

    public func provider(_ provider: CXProvider, perform action: CXAnswerCallAction) {
        if let callId = uuidToCallId[action.callUUID] {
            delegate?.callKitDidAnswer(callId: callId, uuid: action.callUUID)
        }
        action.fulfill()
    }

    public func provider(_ provider: CXProvider, perform action: CXEndCallAction) {
        if let callId = uuidToCallId.removeValue(forKey: action.callUUID) {
            callIdToUUID.removeValue(forKey: callId)
            delegate?.callKitDidEnd(callId: callId, uuid: action.callUUID)
        }
        action.fulfill()
    }

    public func provider(_ provider: CXProvider, perform action: CXStartCallAction) {
        if let callId = uuidToCallId[action.callUUID] {
            delegate?.callKitDidStart(callId: callId, uuid: action.callUUID, handle: action.handle.value)
        }
        action.fulfill()
    }

    public func provider(_ provider: CXProvider, perform action: CXSetMutedCallAction) {
        if let callId = uuidToCallId[action.callUUID] {
            delegate?.callKitDidSetMuted(callId: callId, isMuted: action.isMuted)
        }
        action.fulfill()
    }

    public func provider(_ provider: CXProvider, perform action: CXPlayDTMFCallAction) {
        if let callId = uuidToCallId[action.callUUID] {
            delegate?.callKitDidSendDTMF(callId: callId, digits: action.digits)
        }
        action.fulfill()
    }
}

#else

/// Stub CallKitManager for non-Apple / Linux builds so OmniSimKit compiles cleanly everywhere.
public final class CallKitManager {
    public weak var delegate: CallKitManagerDelegate?

    public init(localizedName: String = "OmniSIM", supportsVideo: Bool = false) {}

    public func reportIncomingCall(
        callId: String,
        handle: String,
        displayName: String? = nil,
        uuid: UUID = UUID(),
        completion: ((Error?) -> Void)? = nil
    ) {
        completion?(nil)
    }

    public func startCall(
        callId: String,
        handle: String,
        uuid: UUID = UUID(),
        completion: ((Error?) -> Void)? = nil
    ) {
        delegate?.callKitDidStart(callId: callId, uuid: uuid, handle: handle)
        completion?(nil)
    }

    public func endCall(callId: String, completion: ((Error?) -> Void)? = nil) {
        delegate?.callKitDidEnd(callId: callId, uuid: UUID())
        completion?(nil)
    }

    public func mute(callId: String, isMuted: Bool, completion: ((Error?) -> Void)? = nil) {
        delegate?.callKitDidSetMuted(callId: callId, isMuted: isMuted)
        completion?(nil)
    }

    public func sendDTMF(callId: String, digits: String, completion: ((Error?) -> Void)? = nil) {
        delegate?.callKitDidSendDTMF(callId: callId, digits: digits)
        completion?(nil)
    }

    public func setAudioRoute(_ route: OmniSimAudioRoute) throws {
        delegate?.callKitDidChangeAudioRoute(route: route)
    }
}

#endif
