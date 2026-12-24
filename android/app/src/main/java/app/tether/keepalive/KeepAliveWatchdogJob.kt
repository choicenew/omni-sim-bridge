// OmniSIM Bridge Source-Available Noncommercial License.
// Copyright (c) 2026 choicenew. All rights reserved.

package app.tether.keepalive

import android.app.job.JobInfo
import android.app.job.JobParameters
import android.app.job.JobScheduler
import android.app.job.JobService
import android.content.ComponentName
import android.content.Context
import java.util.concurrent.TimeUnit

/**
 * Periodic system JobScheduler watchdog (15-minute minimum interval on Android).
 * Acts as a zero-dependency safety net to check bridge health and trigger recovery
 * when an aggressive OEM ROM terminates the background service.
 */
class KeepAliveWatchdogJob : JobService() {

    override fun onStartJob(params: JobParameters?): Boolean {
        if (!enabled) {
            cancel(this)
            return false
        }
        val healthy = try {
            healthCheck?.invoke() ?: true
        } catch (_: Exception) {
            false
        }
        if (!healthy) {
            try {
                onRecover?.invoke(applicationContext)
            } catch (_: Exception) {
                // On Android 12+, background FGS launch may require battery optimization exemption.
            }
        }
        return false
    }

    override fun onStopJob(params: JobParameters?): Boolean = false

    companion object {
        const val JOB_ID: Int = 1003
        private val PERIOD_MS: Long = TimeUnit.MINUTES.toMillis(15)

        @Volatile
        var enabled: Boolean = true

        @Volatile
        var healthCheck: (() -> Boolean)? = null

        @Volatile
        var onRecover: ((Context) -> Unit)? = null

        fun schedule(ctx: Context) {
            val scheduler = ctx.getSystemService(JobScheduler::class.java) ?: return
            if (scheduler.getPendingJob(JOB_ID) != null) return
            try {
                val info = JobInfo.Builder(
                    JOB_ID,
                    ComponentName(ctx, KeepAliveWatchdogJob::class.java),
                )
                    .setPeriodic(PERIOD_MS)
                    .setPersisted(true)
                    .setRequiredNetworkType(JobInfo.NETWORK_TYPE_NONE)
                    .build()
                scheduler.schedule(info)
            } catch (_: Exception) {
            }
        }

        fun cancel(ctx: Context) {
            val scheduler = ctx.getSystemService(JobScheduler::class.java) ?: return
            try {
                scheduler.cancel(JOB_ID)
            } catch (_: Exception) {
            }
        }
    }
}
