// OmniSIM Bridge Source-Available Noncommercial License
// Copyright (c) 2026 choicenew. All rights reserved.
// Noncommercial use only. Commercial rights reserved exclusively to choicenew.
// See LICENSE in the repository root for full terms.

package io.omnisim.bridge

import android.app.Notification
import android.service.notification.NotificationListenerService
import android.service.notification.StatusBarNotification

/**
 * Normalized notification payload forwarded over OmniSIM Bridge (`notify.incoming`).
 */
data class OmniNotificationPayload(
    val key: String,
    val packageName: String,
    val title: String,
    val text: String,
    val postTime: Long
) {
    fun toMap(): Map<String, Any> = mapOf(
        "type" to "notify.incoming",
        "key" to key,
        "packageName" to packageName,
        "title" to title,
        "text" to text,
        "postTime" to postTime
    )
}

/**
 * Sink interface consumed by `MethodChannel("io.omnisim/bridge")` or an `EventChannel`
 * to relay posted notifications and dismissal events without coupling this adapter to `android/app`.
 */
interface OmniNotificationSink {
    fun onNotificationPosted(payload: OmniNotificationPayload)
    fun onNotificationDismissed(key: String, packageName: String, eventType: String = "notify.dismiss")
}

/**
 * Native Android [NotificationListenerService] adapter for cross-device notification forwarding
 * and dismissal sync (`notify.incoming` / `notify.dismiss`).
 */
open class OmniNotificationListenerService(
    private var sink: OmniNotificationSink? = null,
    private var allowlist: Set<String> = emptySet(),
    private var blocklist: Set<String> = emptySet()
) : NotificationListenerService() {

    fun setSink(notificationSink: OmniNotificationSink?) {
        sink = notificationSink
    }

    fun updateFilters(allowlist: Set<String> = emptySet(), blocklist: Set<String> = emptySet()) {
        this.allowlist = allowlist
        this.blocklist = blocklist
    }

    fun shouldForward(packageName: String): Boolean {
        if (packageName.isBlank()) return false
        if (blocklist.contains(packageName)) return false
        if (allowlist.isNotEmpty() && !allowlist.contains(packageName)) return false
        return true
    }

    override fun onNotificationPosted(sbn: StatusBarNotification?) {
        val notification = sbn ?: return
        val pkg = notification.packageName ?: return
        if (!shouldForward(pkg)) return

        val extras = notification.notification?.extras
        val title = extras?.getCharSequence(Notification.EXTRA_TITLE)?.toString().orEmpty()
        val text = extras?.getCharSequence(Notification.EXTRA_TEXT)?.toString().orEmpty()
        val key = notification.key.orEmpty()
        val postTime = notification.postTime

        sink?.onNotificationPosted(
            OmniNotificationPayload(
                key = key,
                packageName = pkg,
                title = title,
                text = text,
                postTime = postTime
            )
        )
    }

    override fun onNotificationRemoved(sbn: StatusBarNotification?) {
        val notification = sbn ?: return
        val pkg = notification.packageName ?: return
        if (!shouldForward(pkg)) return

        val key = notification.key.orEmpty()
        sink?.onNotificationDismissed(
            key = key,
            packageName = pkg,
            eventType = "notify.dismiss"
        )
    }
}
