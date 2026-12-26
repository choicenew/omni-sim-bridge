// SPDX-License-Identifier: LicenseRef-OmniSIM-Noncommercial
// OmniSIM Bridge Source-Available Noncommercial License — Copyright (c) 2026 choicenew. All rights reserved.

import Foundation
#if canImport(CoreHaptics)
import CoreHaptics
#endif
#if canImport(UIKit)
import UIKit
#endif

/// Lightweight, zero-dependency CoreHaptics helper for OmniSIM Bridge on iOS.
///
/// Uses `CHHapticEngine` when hardware supports haptics, and gracefully falls
/// back to `UIImpactFeedbackGenerator` / `UISelectionFeedbackGenerator` (or a
/// no-op off-iOS) when CoreHaptics is unavailable.
public final class OmniHaptics {
    public static let shared = OmniHaptics()

    /// One-tap toggle to enable or disable all haptic feedback.
    public var isEnabled: Bool = true

    #if canImport(CoreHaptics)
    private var engine: CHHapticEngine?
    private let supportsCoreHaptics: Bool
    #endif

    #if canImport(UIKit) && !os(watchOS)
    private let selectionGenerator = UISelectionFeedbackGenerator()
    private let lightImpactGenerator = UIImpactFeedbackGenerator(style: .light)
    private let mediumImpactGenerator = UIImpactFeedbackGenerator(style: .medium)
    #endif

    private init() {
        #if canImport(CoreHaptics)
        self.supportsCoreHaptics = CHHapticEngine.capabilitiesForHardware().supportsHaptics
        #endif
    }

    /// Subtle selection tick for toggles, pickers, and dialpad feedback.
    public func selection() {
        guard isEnabled else { return }
        #if canImport(CoreHaptics)
        if playTransient(intensity: 0.35, sharpness: 0.65) {
            return
        }
        #endif
        #if canImport(UIKit) && !os(watchOS)
        selectionGenerator.prepare()
        selectionGenerator.selectionChanged()
        #endif
    }

    /// Light impact feedback for primary button presses.
    public func lightImpact() {
        guard isEnabled else { return }
        #if canImport(CoreHaptics)
        if playTransient(intensity: 0.55, sharpness: 0.5) {
            return
        }
        #endif
        #if canImport(UIKit) && !os(watchOS)
        lightImpactGenerator.prepare()
        lightImpactGenerator.impactOccurred()
        #endif
    }

    /// Crisp ascending double-tap cue played when a call connects.
    public func callConnected() {
        guard isEnabled else { return }
        #if canImport(CoreHaptics)
        let events: [(time: TimeInterval, intensity: Float, sharpness: Float)] = [
            (0.0, 0.55, 0.45),
            (0.09, 0.85, 0.75)
        ]
        if playPattern(events) {
            return
        }
        #endif
        #if canImport(UIKit) && !os(watchOS)
        mediumImpactGenerator.prepare()
        mediumImpactGenerator.impactOccurred()
        #endif
    }

    /// Softer descending cue played when a call ends.
    public func callEnded() {
        guard isEnabled else { return }
        #if canImport(CoreHaptics)
        let events: [(time: TimeInterval, intensity: Float, sharpness: Float)] = [
            (0.0, 0.65, 0.5),
            (0.11, 0.35, 0.25)
        ]
        if playPattern(events) {
            return
        }
        #endif
        #if canImport(UIKit) && !os(watchOS)
        lightImpactGenerator.prepare()
        lightImpactGenerator.impactOccurred()
        #endif
    }

    #if canImport(CoreHaptics)
    private func ensureEngine() -> CHHapticEngine? {
        guard supportsCoreHaptics else { return nil }
        if let engine = engine {
            return engine
        }
        do {
            let newEngine = try CHHapticEngine()
            newEngine.playsHapticsOnly = true
            newEngine.isAutoShutdownEnabled = true
            newEngine.stoppedHandler = { [weak self] _ in
                self?.engine = nil
            }
            newEngine.resetHandler = { [weak self] in
                try? self?.engine?.start()
            }
            try newEngine.start()
            self.engine = newEngine
            return newEngine
        } catch {
            return nil
        }
    }

    private func playTransient(intensity: Float, sharpness: Float) -> Bool {
        return playPattern([(0.0, intensity, sharpness)])
    }

    private func playPattern(_ specs: [(time: TimeInterval, intensity: Float, sharpness: Float)]) -> Bool {
        guard let engine = ensureEngine() else { return false }
        let events = specs.map { spec in
            CHHapticEvent(
                eventType: .hapticTransient,
                parameters: [
                    CHHapticEventParameter(parameterID: .hapticIntensity, value: spec.intensity),
                    CHHapticEventParameter(parameterID: .hapticSharpness, value: spec.sharpness)
                ],
                relativeTime: spec.time
            )
        }
        do {
            let pattern = try CHHapticPattern(events: events, parameters: [])
            let player = try engine.makePlayer(with: pattern)
            try player.start(atTime: CHHapticTimeImmediate)
            return true
        } catch {
            return false
        }
    }
    #endif
}
