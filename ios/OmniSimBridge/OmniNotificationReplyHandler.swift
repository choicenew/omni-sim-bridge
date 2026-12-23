// OmniSIM Bridge Source-Available Noncommercial License — Copyright (c) 2026 choicenew. All rights reserved.

import Foundation

/// Delegate notified when a user submits an inline quick reply from a
/// forwarded cross-device notification on iOS.
public protocol OmniNotificationReplyDelegate: AnyObject {
    func didSubmitQuickReply(
        notificationId: String,
        replyKey: String,
        text: String,
        sourceDeviceId: String
    )
}

/// Constants shared between the notification category registration and response handler.
public enum OmniNotificationReplyConstants {
    public static let categoryIdentifier = "io.omnisim.notification.replyable"
    public static let replyActionIdentifier = "io.omnisim.action.quickReply"
    public static let userInfoNotificationId = "notification_id"
    public static let userInfoReplyKey = "reply_key"
    public static let userInfoSourceDeviceId = "source_device_id"
}

/// Registers iOS `UNTextInputNotificationAction` categories and routes inline
/// notification replies back to the originating device via `OmniNotificationReplyDelegate`.
public final class OmniNotificationReplyHandler {
    public weak var delegate: OmniNotificationReplyDelegate?

    public init(delegate: OmniNotificationReplyDelegate? = nil) {
        self.delegate = delegate
    }

    /// Dispatches a validated quick reply payload to the delegate.
    /// Returns `true` when the payload was non-empty and forwarded.
    @discardableResult
    public func routeReply(
        notificationId: String,
        replyKey: String,
        text: String,
        sourceDeviceId: String
    ) -> Bool {
        let trimmed = text.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !notificationId.isEmpty,
              !replyKey.isEmpty,
              !sourceDeviceId.isEmpty,
              !trimmed.isEmpty else {
            return false
        }
        delegate?.didSubmitQuickReply(
            notificationId: notificationId,
            replyKey: replyKey,
            text: trimmed,
            sourceDeviceId: sourceDeviceId
        )
        return true
    }
}

#if canImport(UserNotifications) && !os(macOS)
import UserNotifications

public extension OmniNotificationReplyHandler {
    /// Registers the quick-reply notification category with `UNUserNotificationCenter`.
    static func registerCategories(
        center: UNUserNotificationCenter = .current()
    ) {
        let replyAction = UNTextInputNotificationAction(
            identifier: OmniNotificationReplyConstants.replyActionIdentifier,
            title: "Reply",
            options: [],
            textInputButtonTitle: "Send",
            textInputPlaceholder: "Type a quick reply..."
        )
        let category = UNNotificationCategory(
            identifier: OmniNotificationReplyConstants.categoryIdentifier,
            actions: [replyAction],
            intentIdentifiers: [],
            options: [.customDismissAction]
        )
        center.getNotificationCategories { existing in
            var updated = existing
            updated.insert(category)
            center.setNotificationCategories(updated)
        }
    }

    /// Extracts `UNTextInputNotificationResponse.userText` and forwards it to the delegate.
    @discardableResult
    func handleNotificationResponse(
        _ response: UNNotificationResponse
    ) -> Bool {
        guard response.actionIdentifier == OmniNotificationReplyConstants.replyActionIdentifier,
              let textResponse = response as? UNTextInputNotificationResponse else {
            return false
        }
        let userInfo = response.notification.request.content.userInfo
        guard let notificationId = userInfo[OmniNotificationReplyConstants.userInfoNotificationId] as? String,
              let replyKey = userInfo[OmniNotificationReplyConstants.userInfoReplyKey] as? String,
              let sourceDeviceId = userInfo[OmniNotificationReplyConstants.userInfoSourceDeviceId] as? String else {
            return false
        }
        return routeReply(
            notificationId: notificationId,
            replyKey: replyKey,
            text: textResponse.userText,
            sourceDeviceId: sourceDeviceId
        )
    }
}
#endif
