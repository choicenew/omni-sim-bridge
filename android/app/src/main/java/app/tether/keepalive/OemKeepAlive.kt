// OmniSIM Bridge Source-Available Noncommercial License.
// Copyright (c) 2026 choicenew. All rights reserved.

package app.tether.keepalive

import android.app.ActivityManager
import android.app.ApplicationExitInfo
import android.app.NotificationManager
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.media.AudioFocusRequest
import android.media.AudioManager
import android.net.Uri
import android.os.Build
import android.os.PowerManager
import android.provider.Settings
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale

/** Major Android OEM families with custom background / lock-screen restrictions. */
enum class OemBrand(val displayName: String) {
    XIAOMI("Xiaomi HyperOS / MIUI"),
    HUAWEI("Huawei HarmonyOS / EMUI"),
    HONOR("Honor MagicOS"),
    OPPO("OPPO / OnePlus / realme (ColorOS)"),
    VIVO("vivo / iQOO (OriginOS / Funtouch)"),
    SAMSUNG("Samsung One UI"),
    MEIZU("Meizu Flyme"),
    AOSP("Android (AOSP / Generic)"),
}

/** Brand-specific checklist copy for the 4 mandatory keep-alive settings. */
data class OemKeepAliveProfile(
    val brand: OemBrand,
    val batteryStepLabel: String,
    val autoStartStepLabel: String,
    val lockScreenStepLabel: String,
    val fullScreenCallStepLabel: String,
    val recentTaskHint: String,
)

/**
 * OEM vendor detection and deep-link intent builders for background survival
 * and full-screen incoming call notifications across major Android ROMs.
 */
object OemKeepAliveHelper {
    private const val POWERKEEPER_PACKAGE = "com.miui.powerkeeper"
    private const val POWERKEEPER_POLICY_ACTIVITY = "com.miui.powerkeeper.ui.HiddenAppsConfigActivity"
    private const val MILLET_NO_RESTRICT_APP = "MILLET_NO_RESTRICT_APP"

    fun detectBrand(manufacturer: String?, brand: String?): OemBrand {
        val m = manufacturer?.trim()?.lowercase(Locale.US).orEmpty()
        val b = brand?.trim()?.lowercase(Locale.US).orEmpty()
        val combined = "$m $b"

        if (containsAny(combined, "xiaomi", "redmi", "poco", "blackshark")) {
            return OemBrand.XIAOMI
        }
        // Check Honor before Huawei because older Honor devices report manufacturer=huawei, brand=honor.
        if (containsAny(combined, "honor", "hihonor")) {
            return OemBrand.HONOR
        }
        if (containsAny(combined, "huawei")) {
            return OemBrand.HUAWEI
        }
        if (containsAny(combined, "oppo", "realme", "oneplus")) {
            return OemBrand.OPPO
        }
        if (containsAny(combined, "vivo", "iqoo")) {
            return OemBrand.VIVO
        }
        if (containsAny(combined, "samsung")) {
            return OemBrand.SAMSUNG
        }
        if (containsAny(combined, "meizu")) {
            return OemBrand.MEIZU
        }
        return OemBrand.AOSP
    }

    fun currentBrand(): OemBrand = detectBrand(Build.MANUFACTURER, Build.BRAND)

    fun profileFor(brand: OemBrand): OemKeepAliveProfile =
        when (brand) {
            OemBrand.XIAOMI -> OemKeepAliveProfile(
                brand = brand,
                batteryStepLabel = "Set battery saver policy to No restrictions",
                autoStartStepLabel = "Enable Autostart",
                lockScreenStepLabel = "Allow Show on Lock screen and Pop-up windows in background",
                fullScreenCallStepLabel = "Allow Full-screen incoming call notifications",
                recentTaskHint = "Lock the app in Recents to prevent one-tap memory clearing.",
            )
            OemBrand.HUAWEI -> OemKeepAliveProfile(
                brand = brand,
                batteryStepLabel = "Exempt app from battery optimization",
                autoStartStepLabel = "Switch App launch to Manage manually (enable all 3 toggles)",
                lockScreenStepLabel = "Allow Display over other apps / lock-screen display",
                fullScreenCallStepLabel = "Allow Full-screen incoming call notifications",
                recentTaskHint = "Pull down the app card in Recents to lock it.",
            )
            OemBrand.HONOR -> OemKeepAliveProfile(
                brand = brand,
                batteryStepLabel = "Exempt app from battery optimization",
                autoStartStepLabel = "Switch App launch to Manage manually (enable all 3 toggles)",
                lockScreenStepLabel = "Allow Display over other apps / lock-screen display",
                fullScreenCallStepLabel = "Allow Full-screen incoming call notifications",
                recentTaskHint = "Pull down the app card in Recents to lock it.",
            )
            OemBrand.OPPO -> OemKeepAliveProfile(
                brand = brand,
                batteryStepLabel = "Set battery optimization to Allow background activity",
                autoStartStepLabel = "Enable Allow auto-launch / startup management",
                lockScreenStepLabel = "Allow Display over other apps / background pop-ups",
                fullScreenCallStepLabel = "Allow Full-screen incoming call notifications",
                recentTaskHint = "Tap the menu on the app card in Recents and choose Lock.",
            )
            OemBrand.VIVO -> OemKeepAliveProfile(
                brand = brand,
                batteryStepLabel = "Allow high background power consumption",
                autoStartStepLabel = "Enable Autostart permission",
                lockScreenStepLabel = "Allow Background pop-ups and Lock-screen display",
                fullScreenCallStepLabel = "Allow Full-screen incoming call notifications",
                recentTaskHint = "Pull down the app card in Recents to lock it.",
            )
            OemBrand.SAMSUNG -> OemKeepAliveProfile(
                brand = brand,
                batteryStepLabel = "Set battery usage to Unrestricted",
                autoStartStepLabel = "Add app to Never sleeping apps",
                lockScreenStepLabel = "Allow Appear on top (recommended)",
                fullScreenCallStepLabel = "Allow Full-screen incoming call notifications",
                recentTaskHint = "In Device care -> Battery -> Background usage limits, add app to Never sleeping apps.",
            )
            OemBrand.MEIZU -> OemKeepAliveProfile(
                brand = brand,
                batteryStepLabel = "Ignore battery optimization for background operation",
                autoStartStepLabel = "Allow background running and autostart in Security manager",
                lockScreenStepLabel = "Allow Floating window / lock-screen display",
                fullScreenCallStepLabel = "Allow Full-screen incoming call notifications",
                recentTaskHint = "Lock the app in Recents to keep the bridge alive.",
            )
            OemBrand.AOSP -> OemKeepAliveProfile(
                brand = brand,
                batteryStepLabel = "Set battery optimization to Unrestricted / Don't optimize",
                autoStartStepLabel = "Confirm unrestricted background usage and background data",
                lockScreenStepLabel = "Allow Display over other apps (recommended)",
                fullScreenCallStepLabel = "Allow Full-screen incoming call notifications",
                recentTaskHint = "If your ROM adds custom killers, exclude the app in battery/autostart settings.",
            )
        }

    fun currentProfile(): OemKeepAliveProfile = profileFor(currentBrand())

    fun isBatteryUnrestricted(ctx: Context): Boolean {
        if (currentBrand() == OemBrand.XIAOMI) {
            try {
                val list = Settings.System.getString(ctx.contentResolver, MILLET_NO_RESTRICT_APP)
                if (list != null) {
                    val pkg = ctx.packageName
                    return list.split(',').any { it.trim() == pkg }
                }
            } catch (_: SecurityException) {
            }
        }
        val pm = ctx.getSystemService(PowerManager::class.java)
        return pm != null && pm.isIgnoringBatteryOptimizations(ctx.packageName)
    }

    fun isBackgroundRestricted(ctx: Context): Boolean {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.P) return false
        val am = ctx.getSystemService(ActivityManager::class.java)
        return am != null && am.isBackgroundRestricted
    }

    fun areNotificationsEnabled(ctx: Context): Boolean {
        val nm = ctx.getSystemService(NotificationManager::class.java)
        return nm == null || nm.areNotificationsEnabled()
    }

    fun canUseFullScreenIntent(ctx: Context): Boolean {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.UPSIDE_DOWN_CAKE) return true
        val nm = ctx.getSystemService(NotificationManager::class.java)
        return nm == null || nm.canUseFullScreenIntent()
    }

    fun canDrawOverlays(ctx: Context): Boolean = Settings.canDrawOverlays(ctx)

    fun batteryOptimizationIntents(ctx: Context, brand: OemBrand = currentBrand()): List<Intent> {
        val candidates = mutableListOf<Intent>()
        if (brand == OemBrand.XIAOMI) {
            val miui = componentIntent(POWERKEEPER_PACKAGE, POWERKEEPER_POLICY_ACTIVITY).apply {
                putExtra("package_name", ctx.packageName)
                putExtra(
                    "package_label",
                    ctx.applicationInfo.loadLabel(ctx.packageManager).toString(),
                )
            }
            candidates.add(miui)
        }
        candidates.add(
            Intent(Settings.ACTION_REQUEST_IGNORE_BATTERY_OPTIMIZATIONS).apply {
                data = Uri.parse("package:${ctx.packageName}")
            },
        )
        when (brand) {
            OemBrand.OPPO -> {
                candidates.add(componentIntent("com.oplus.battery", "com.oplus.powermanager.fuelgaue.PowerUsageModelActivity"))
                candidates.add(componentIntent("com.coloros.oppoguardelf", "com.coloros.powermanager.fuelgaue.PowerUsageModelActivity"))
            }
            OemBrand.VIVO -> {
                candidates.add(componentIntent("com.vivo.abe", "com.vivo.applicationbehaviorengine.ui.ExcessivePowerManagerActivity"))
            }
            OemBrand.SAMSUNG -> {
                candidates.add(componentIntent("com.samsung.android.lool", "com.samsung.android.sm.battery.ui.BatteryActivity"))
                candidates.add(componentIntent("com.samsung.android.sm", "com.samsung.android.sm.battery.ui.BatteryActivity"))
            }
            else -> Unit
        }
        candidates.add(Intent(Settings.ACTION_IGNORE_BATTERY_OPTIMIZATION_SETTINGS))
        return candidates
    }

    fun autoStartIntents(ctx: Context, brand: OemBrand = currentBrand()): List<Intent> {
        val candidates = mutableListOf<Intent>()
        when (brand) {
            OemBrand.XIAOMI -> {
                candidates.add(componentIntent("com.miui.securitycenter", "com.miui.permcenter.autostart.AutoStartManagementActivity"))
            }
            OemBrand.HUAWEI -> {
                candidates.add(componentIntent("com.huawei.systemmanager", "com.huawei.systemmanager.startupmgr.ui.StartupNormalAppListActivity"))
                candidates.add(componentIntent("com.huawei.systemmanager", "com.huawei.systemmanager.appcontrol.activity.StartupAppControlActivity"))
                candidates.add(componentIntent("com.huawei.systemmanager", "com.huawei.systemmanager.optimize.process.ProtectActivity"))
            }
            OemBrand.HONOR -> {
                candidates.add(componentIntent("com.hihonor.systemmanager", "com.hihonor.systemmanager.startupmgr.ui.StartupNormalAppListActivity"))
                candidates.add(componentIntent("com.hihonor.systemmanager", "com.hihonor.systemmanager.appcontrol.activity.StartupAppControlActivity"))
                candidates.add(componentIntent("com.hihonor.systemmanager", "com.hihonor.systemmanager.optimize.process.ProtectActivity"))
                candidates.add(componentIntent("com.hihonor.systemmanager", "com.hihonor.systemmanager.optimize.bootstart.BootStartActivity"))
                // Older Honor ROMs ship Huawei systemmanager.
                candidates.add(componentIntent("com.huawei.systemmanager", "com.huawei.systemmanager.startupmgr.ui.StartupNormalAppListActivity"))
                candidates.add(componentIntent("com.huawei.systemmanager", "com.huawei.systemmanager.optimize.process.ProtectActivity"))
            }
            OemBrand.OPPO -> {
                candidates.add(componentIntent("com.oplus.safecenter", "com.oplus.safecenter.startupapp.StartupAppListActivity"))
                candidates.add(componentIntent("com.coloros.safecenter", "com.coloros.safecenter.permission.startup.StartupAppListActivity"))
                candidates.add(componentIntent("com.coloros.safecenter", "com.coloros.safecenter.startupapp.StartupAppListActivity"))
                candidates.add(componentIntent("com.oppo.safe", "com.oppo.safe.permission.startup.StartupAppListActivity"))
                candidates.add(componentIntent("com.oneplus.security", "com.oneplus.security.chainlaunch.view.ChainLaunchAppListActivity"))
            }
            OemBrand.VIVO -> {
                candidates.add(componentIntent("com.vivo.permissionmanager", "com.vivo.permissionmanager.activity.BgStartUpManagerActivity"))
                candidates.add(componentIntent("com.iqoo.secure", "com.iqoo.secure.ui.phoneoptimize.BgStartUpManager"))
                candidates.add(componentIntent("com.iqoo.secure", "com.iqoo.secure.ui.phoneoptimize.AddWhiteListActivity"))
            }
            OemBrand.SAMSUNG -> {
                candidates.add(componentIntent("com.samsung.android.lool", "com.samsung.android.sm.ui.battery.BatteryActivity"))
                candidates.add(componentIntent("com.samsung.android.lool", "com.samsung.android.sm.battery.ui.BatteryActivity"))
                candidates.add(componentIntent("com.samsung.android.sm", "com.samsung.android.sm.battery.ui.BatteryActivity"))
            }
            OemBrand.MEIZU -> {
                candidates.add(
                    Intent("com.meizu.safe.security.SHOW_APPSEC").apply {
                        addCategory(Intent.CATEGORY_DEFAULT)
                        putExtra("packageName", ctx.packageName)
                    },
                )
                candidates.add(componentIntent("com.meizu.safe", "com.meizu.safe.permission.SmartBGActivity"))
            }
            OemBrand.AOSP -> Unit
        }
        candidates.add(appDetailsIntent(ctx))
        return candidates
    }

    fun lockscreenOverlayIntents(ctx: Context, brand: OemBrand = currentBrand()): List<Intent> {
        val candidates = mutableListOf<Intent>()
        when (brand) {
            OemBrand.XIAOMI -> {
                candidates.add(
                    Intent("miui.intent.action.APP_PERM_EDITOR").apply {
                        setClassName(
                            "com.miui.securitycenter",
                            "com.miui.permcenter.permissions.PermissionsEditorActivity",
                        )
                        putExtra("extra_pkgname", ctx.packageName)
                    },
                )
            }
            OemBrand.HUAWEI -> {
                candidates.add(componentIntent("com.huawei.systemmanager", "com.huawei.systemmanager.addviewmonitor.AddViewMonitorActivity"))
            }
            OemBrand.HONOR -> {
                candidates.add(componentIntent("com.hihonor.systemmanager", "com.hihonor.systemmanager.addviewmonitor.AddViewMonitorActivity"))
                candidates.add(componentIntent("com.huawei.systemmanager", "com.huawei.systemmanager.addviewmonitor.AddViewMonitorActivity"))
            }
            OemBrand.OPPO -> {
                candidates.add(componentIntent("com.oplus.safecenter", "com.oplus.safecenter.permission.floatwindow.FloatWindowListActivity"))
                candidates.add(componentIntent("com.coloros.safecenter", "com.coloros.safecenter.permission.floatwindow.FloatWindowListActivity"))
            }
            OemBrand.VIVO -> {
                candidates.add(
                    componentIntent("com.vivo.permissionmanager", "com.vivo.permissionmanager.activity.SoftPermissionDetailActivity")
                        .putExtra("packagename", ctx.packageName),
                )
                candidates.add(
                    componentIntent("com.iqoo.secure", "com.iqoo.secure.safeguard.SoftPermissionDetailActivity")
                        .putExtra("packagename", ctx.packageName),
                )
            }
            OemBrand.MEIZU -> {
                candidates.add(
                    Intent("com.meizu.safe.security.SHOW_APPSEC").apply {
                        addCategory(Intent.CATEGORY_DEFAULT)
                        putExtra("packageName", ctx.packageName)
                    },
                )
            }
            OemBrand.SAMSUNG, OemBrand.AOSP -> Unit
        }
        candidates.add(
            Intent(Settings.ACTION_MANAGE_OVERLAY_PERMISSION).apply {
                data = Uri.parse("package:${ctx.packageName}")
            },
        )
        candidates.add(appDetailsIntent(ctx))
        return candidates
    }

    fun fullScreenIntentSettingsIntents(ctx: Context, channelId: String? = null): List<Intent> {
        val candidates = mutableListOf<Intent>()
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.UPSIDE_DOWN_CAKE) {
            candidates.add(
                Intent(Settings.ACTION_MANAGE_APP_USE_FULL_SCREEN_INTENT).apply {
                    data = Uri.parse("package:${ctx.packageName}")
                },
            )
        }
        if (!channelId.isNullOrBlank()) {
            candidates.add(
                Intent(Settings.ACTION_CHANNEL_NOTIFICATION_SETTINGS).apply {
                    putExtra(Settings.EXTRA_APP_PACKAGE, ctx.packageName)
                    putExtra(Settings.EXTRA_CHANNEL_ID, channelId)
                },
            )
        }
        candidates.add(
            Intent(Settings.ACTION_APP_NOTIFICATION_SETTINGS).apply {
                putExtra(Settings.EXTRA_APP_PACKAGE, ctx.packageName)
            },
        )
        candidates.add(appDetailsIntent(ctx))
        return candidates
    }

    fun appDetailsIntent(ctx: Context): Intent =
        Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS).apply {
            data = Uri.parse("package:${ctx.packageName}")
        }

    fun openBatteryOptimization(ctx: Context): Boolean =
        launchFirst(ctx, batteryOptimizationIntents(ctx))

    fun openAutoStartOrBackgroundSettings(ctx: Context): Boolean =
        launchFirst(ctx, autoStartIntents(ctx))

    fun openLockscreenOrPopupPermissions(ctx: Context): Boolean =
        launchFirst(ctx, lockscreenOverlayIntents(ctx))

    fun openFullScreenIntentSettings(ctx: Context, channelId: String? = null): Boolean =
        launchFirst(ctx, fullScreenIntentSettingsIntents(ctx, channelId))

    fun openAppDetails(ctx: Context): Boolean = tryStart(ctx, appDetailsIntent(ctx))

    private fun componentIntent(pkg: String, cls: String): Intent =
        Intent().setComponent(ComponentName(pkg, cls))

    private fun launchFirst(ctx: Context, candidates: List<Intent>): Boolean {
        val pm = ctx.packageManager
        for (intent in candidates) {
            if (!isResolvable(pm, intent)) continue
            if (tryStart(ctx, intent)) return true
        }
        return false
    }

    private fun isResolvable(pm: PackageManager, intent: Intent): Boolean =
        try {
            val list = pm.queryIntentActivities(intent, PackageManager.MATCH_DEFAULT_ONLY)
            list.isNotEmpty()
        } catch (_: Exception) {
            false
        }

    private fun tryStart(ctx: Context, intent: Intent): Boolean =
        try {
            ctx.startActivity(intent)
            true
        } catch (_: Exception) {
            false
        }

    private fun containsAny(haystack: String, vararg needles: String): Boolean =
        needles.any { haystack.contains(it) }
}

/** Structured record of a recent process exit reason (Android 11+). */
data class ExitReasonEntry(
    val timestampMs: Long,
    val reasonCode: Int,
    val reasonLabel: String,
    val description: String,
)

/** Reads recent process exit diagnostics safely on API 26+ (uses API 30 API when available). */
object ExitReasonDiagnostics {
    fun recentExitReasons(ctx: Context, maxCount: Int = 5): List<ExitReasonEntry> {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.R || maxCount <= 0) {
            return emptyList()
        }
        return try {
            val am = ctx.getSystemService(ActivityManager::class.java) ?: return emptyList()
            val infos = am.getHistoricalProcessExitReasons(ctx.packageName, 0, maxCount)
            infos.take(maxCount).map { info ->
                val rawDesc = info.description?.trim().orEmpty()
                val shortDesc = if (rawDesc.length > 60) rawDesc.substring(0, 60) + "…" else rawDesc
                ExitReasonEntry(
                    timestampMs = info.timestamp,
                    reasonCode = info.reason,
                    reasonLabel = reasonLabel(info.reason),
                    description = shortDesc,
                )
            }
        } catch (_: Exception) {
            emptyList()
        }
    }

    fun formatRecentExits(ctx: Context, maxCount: Int = 5): String {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.R) {
            return "Android < 11: historical process exit reasons unavailable"
        }
        val entries = recentExitReasons(ctx, maxCount)
        if (entries.isEmpty()) return "No recent exit records"
        val fmt = SimpleDateFormat("MM-dd HH:mm", Locale.US)
        return entries.joinToString("\n") { entry ->
            val ts = fmt.format(Date(entry.timestampMs))
            val suffix = if (entry.description.isNotEmpty()) " (${entry.description})" else ""
            "• $ts ${entry.reasonLabel}$suffix"
        }
    }

    fun reasonLabel(reason: Int): String =
        when (reason) {
            ApplicationExitInfo.REASON_EXIT_SELF -> "EXIT_SELF"
            ApplicationExitInfo.REASON_SIGNALED -> "SIGNALED"
            ApplicationExitInfo.REASON_LOW_MEMORY -> "LOW_MEMORY (LMK)"
            ApplicationExitInfo.REASON_CRASH -> "CRASH (Java)"
            ApplicationExitInfo.REASON_CRASH_NATIVE -> "CRASH_NATIVE"
            ApplicationExitInfo.REASON_ANR -> "ANR"
            ApplicationExitInfo.REASON_INITIALIZATION_FAILURE -> "INITIALIZATION_FAILURE"
            ApplicationExitInfo.REASON_PERMISSION_CHANGE -> "PERMISSION_CHANGE"
            ApplicationExitInfo.REASON_EXCESSIVE_RESOURCE_USAGE -> "EXCESSIVE_RESOURCE_USAGE"
            ApplicationExitInfo.REASON_USER_REQUESTED -> "USER_REQUESTED"
            ApplicationExitInfo.REASON_USER_STOPPED -> "USER_STOPPED"
            ApplicationExitInfo.REASON_DEPENDENCY_DIED -> "DEPENDENCY_DIED"
            ApplicationExitInfo.REASON_OTHER -> "OTHER"
            14 -> "FREEZER" // ApplicationExitInfo.REASON_FREEZER (API 33+)
            15 -> "PACKAGE_STATE_CHANGE" // API 34+
            16 -> "PACKAGE_UPDATED" // API 34+
            else -> "UNKNOWN($reason)"
        }
}

/** Ensures call audio routing never leaves ringtone / SMS volume ducked or stuck in earpiece. */
object AudioModeGuard {
    /**
     * Resets [audioManager] back to [AudioManager.MODE_NORMAL], clears speakerphone/communication
     * device selection, unmutes the microphone, and optionally abandons a transient [focusRequest].
     */
    @Suppress("DEPRECATION")
    fun resetAfterCall(audioManager: AudioManager, focusRequest: AudioFocusRequest? = null) {
        try {
            if (focusRequest != null) {
                audioManager.abandonAudioFocusRequest(focusRequest)
            }
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
                audioManager.clearCommunicationDevice()
            }
            audioManager.isSpeakerphoneOn = false
            audioManager.isMicrophoneMute = false
            audioManager.mode = AudioManager.MODE_NORMAL
        } catch (_: Exception) {
        }
    }
}
