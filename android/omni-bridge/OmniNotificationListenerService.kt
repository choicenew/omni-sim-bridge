// OmniSIM Bridge Source-Available Noncommercial License
// Copyright (c) 2026 choicenew. All rights reserved.
// Noncommercial use only. Commercial rights reserved exclusively to choicenew.
// See LICENSE in the repository root for full terms.

package io.omnisim.bridge

import android.app.Notification
import android.app.PendingIntent
import android.app.RemoteInput
import android.content.Intent
import android.os.Bundle
import android.service.notification.NotificationListenerService
import android.service.notification.StatusBarNotification
import java.util.concurrent.ConcurrentHashMap

/**
 * Normalized notification payload forwarded over OmniSIM Bridge (`notify.incoming`).
 */
data class OmniNotificationPayload(
    val key: String,
    val packageName: String,
    val title: String,
    val text: String,
    val postTime: Long,
    val canReply: Boolean = false,
    val replyKey: String? = null
) {
    fun toMap(): Map<String, Any?> = mapOf(
        "type" to "notify.incoming",
        "key" to key,
        "packageName" to packageName,
        "title" to title,
        "text" to text,
        "postTime" to postTime,
        "canReply" to canReply,
        "replyKey" to replyKey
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

private data class CachedReplyAction(
    val action: Notification.Action,
    val remoteInputs: Array<RemoteInput>
)

/**
 * Native Android [NotificationListenerService] adapter for cross-device notification forwarding,
 * dismissal sync (`notify.incoming` / `notify.dismiss`), and inline `RemoteInput` quick reply
 * (`notify.reply`).
 */
open class OmniNotificationListenerService(
    private var sink: OmniNotificationSink? = null,
    private var allowlist: Set<String> = emptySet(),
    private var blocklist: Set<String> = emptySet()
) : NotificationListenerService() {

    private val activeReplyActions = ConcurrentHashMap<String, CachedReplyAction>()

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

    private fun findReplyAction(notification: Notification?): CachedReplyAction? {
        val actions = notification?.actions ?: return null
        for (action in actions) {
            val remoteInputs = action?.remoteInputs
            if (remoteInputs != null && remoteInputs.isNotEmpty() && action.actionIntent != null) {
                return CachedReplyAction(action = action, remoteInputs = remoteInputs)
            }
        }
        return null
    }

    override fun onNotificationPosted(sbn: StatusBarNotification?) {
        val notification = sbn ?: return
        val pkg = notification.packageName ?: return
        if (!shouldForward(pkg)) return

        val key = notification.key.orEmpty()
        val extras = notification.notification?.extras
        val title = extras?.getCharSequence(Notification.EXTRA_TITLE)?.toString().orEmpty()
        val text = extras?.getCharSequence(Notification.EXTRA_TEXT)?.toString().orEmpty()
        val postTime = notification.postTime

        val replyAction = findReplyAction(notification.notification)
        val canReply = replyAction != null && key.isNotEmpty()
        val replyKey = if (canReply) key else null

        if (canReply && replyAction != null) {
            activeReplyActions[key] = replyAction
        } else if (key.isNotEmpty()) {
            activeReplyActions.remove(key)
        }

        sink?.onNotificationPosted(
            OmniNotificationPayload(
                key = key,
                packageName = pkg,
                title = title,
                text = text,
                postTime = postTime,
                canReply = canReply,
                replyKey = replyKey
            )
        )
    }

    override fun onNotificationRemoved(sbn: StatusBarNotification?) {
        val notification = sbn ?: return
        val key = notification.key.orEmpty()
        if (key.isNotEmpty()) {
            activeReplyActions.remove(key)
        }

        val pkg = notification.packageName ?: return
        if (!shouldForward(pkg)) return

        sink?.onNotificationDismissed(
            key = key,
            packageName = pkg,
            eventType = "notify.dismiss"
        )
    }

    /**
     * Submits an inline quick reply to the cached `Notification.Action` matching [replyKey].
     *
     * Returns `true` if the `PendingIntent` was dispatched, or `false` if [replyKey] is blank/missing/expired,
     * [replyText] is blank, or the target `PendingIntent` was canceled.
     */
    fun sendQuickReply(replyKey: String, replyText: String): Boolean {
        if (replyKey.isBlank() || replyText.isBlank()) return false
        val cached = activeReplyActions[replyKey] ?: return false
        val intent = Intent()
        val bundle = Bundle()
        for (remoteInput in cached.remoteInputs) {
            bundle.putCharSequence(remoteInput.resultKey, replyText)
        }
        RemoteInput.addResultsToIntent(cached.remoteInputs, intent, bundle)
        return try {
            cached.action.actionIntent.send(this, 0, intent)
            true
        } catch (_: PendingIntent.CanceledException) {
            activeReplyActions.remove(replyKey)
            false
        }
    }
}
