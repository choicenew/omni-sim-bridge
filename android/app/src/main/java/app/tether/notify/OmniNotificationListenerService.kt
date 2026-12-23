// OmniSIM Bridge Source-Available Noncommercial License.
// Copyright (c) 2026 choicenew. All rights reserved.

package app.tether.notify

import android.app.Notification
import android.app.PendingIntent
import android.app.RemoteInput
import android.content.Intent
import android.os.Bundle
import android.service.notification.NotificationListenerService
import android.service.notification.StatusBarNotification
import java.util.concurrent.ConcurrentHashMap

/** Snapshot of an Android notification captured for OmniSIM forwarding. */
data class CapturedNotification(
    val key: String,
    val packageName: String,
    val title: String,
    val text: String,
    val postTime: Long,
    val canReply: Boolean,
    val replyKey: String?,
)

/** Cached Android direct-reply action tied to a notification key. */
data class CachedReplyAction(
    val remoteInputs: Array<RemoteInput>,
    val resultKey: String,
    val actionIntent: PendingIntent,
    val actionTitle: String,
) {
    override fun equals(other: Any?): Boolean {
        if (this === other) return true
        if (other !is CachedReplyAction) return false
        return remoteInputs.contentEquals(other.remoteInputs) &&
            resultKey == other.resultKey &&
            actionIntent == other.actionIntent &&
            actionTitle == other.actionTitle
    }

    override fun hashCode(): Int {
        var result = remoteInputs.contentHashCode()
        result = 31 * result + resultKey.hashCode()
        result = 31 * result + actionIntent.hashCode()
        result = 31 * result + actionTitle.hashCode()
        return result
    }
}

/** Consumer hook wired by `app.tether` or a Flutter plugin bridge. */
interface OmniNotificationSink {
    fun onNotificationPosted(notification: CapturedNotification)
    fun onNotificationRemoved(key: String, packageName: String)
}

/**
 * Android NotificationListenerService that captures active notifications and
 * caches direct-reply actions so paired OmniSIM devices can reply remotely.
 */
class OmniNotificationListenerService : NotificationListenerService() {

    private val replyActions = ConcurrentHashMap<String, CachedReplyAction>()

    override fun onListenerConnected() {
        super.onListenerConnected()
        instance = this
    }

    override fun onListenerDisconnected() {
        if (instance === this) {
            instance = null
        }
        replyActions.clear()
        super.onListenerDisconnected()
    }

    override fun onDestroy() {
        if (instance === this) {
            instance = null
        }
        replyActions.clear()
        super.onDestroy()
    }

    override fun onNotificationPosted(sbn: StatusBarNotification?) {
        if (sbn == null) return
        val notification = sbn.notification ?: return
        val key = sbn.key ?: return
        val extras = notification.extras

        val title = extras?.getCharSequence(Notification.EXTRA_TITLE)?.toString().orEmpty()
        val text = extras?.getCharSequence(Notification.EXTRA_TEXT)?.toString().orEmpty()

        val replyAction = extractReplyAction(notification)
        if (replyAction != null) {
            replyActions[key] = replyAction
        } else {
            replyActions.remove(key)
        }

        val captured = CapturedNotification(
            key = key,
            packageName = sbn.packageName.orEmpty(),
            title = title,
            text = text,
            postTime = sbn.postTime,
            canReply = replyAction != null,
            replyKey = if (replyAction != null) key else null,
        )
        sink?.onNotificationPosted(captured)
    }

    override fun onNotificationRemoved(sbn: StatusBarNotification?) {
        if (sbn == null) return
        val key = sbn.key ?: return
        replyActions.remove(key)
        sink?.onNotificationRemoved(key, sbn.packageName.orEmpty())
    }

    /**
     * Dispatches a quick-reply text using the cached [RemoteInput] and [PendingIntent]
     * for [replyKey]. Returns `true` if the reply intent was sent successfully.
     */
    fun sendQuickReply(replyKey: String, replyText: String): Boolean {
        if (replyKey.isEmpty()) return false
        val cached = replyActions[replyKey] ?: return false
        val fillInIntent = Intent()
        val results = Bundle().apply {
            putCharSequence(cached.resultKey, replyText)
        }
        RemoteInput.addResultsToIntent(cached.remoteInputs, fillInIntent, results)
        return try {
            cached.actionIntent.send(applicationContext, 0, fillInIntent)
            true
        } catch (_: PendingIntent.CanceledException) {
            replyActions.remove(replyKey)
            false
        } catch (_: SecurityException) {
            false
        }
    }

    /** Returns whether a cached direct-reply action is currently available for [replyKey]. */
    fun hasReplyAction(replyKey: String): Boolean = replyActions.containsKey(replyKey)

    private fun extractReplyAction(notification: Notification): CachedReplyAction? {
        val actions = notification.actions ?: return null
        for (action in actions) {
            val intent = action.actionIntent ?: continue
            val inputs = action.remoteInputs ?: continue
            if (inputs.isEmpty()) continue
            val targetInput = inputs.firstOrNull { it.allowFreeFormInput } ?: inputs.first()
            return CachedReplyAction(
                remoteInputs = inputs,
                resultKey = targetInput.resultKey,
                actionIntent = intent,
                actionTitle = action.title?.toString().orEmpty(),
            )
        }
        return null
    }

    companion object {
        @Volatile
        var instance: OmniNotificationListenerService? = null

        @Volatile
        var sink: OmniNotificationSink? = null
    }
}
