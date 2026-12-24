// OmniSIM Bridge Source-Available Noncommercial License.
// Copyright (c) 2026 choicenew. All rights reserved.

package app.tether.esim

import java.util.Locale

/** Ordered stages for a guarded remote STK eSIM profile switch. */
enum class StkSwitchStep {
    WAKE_SCREEN,
    OPEN_SIM_INFO,
    OPEN_STK,
    SELECT_PROFILE,
    SLEEP_SCREEN,
    VERIFY_ICCID,
    COMPLETED,
    ABORTED,
}

/** Safety rejections that halt a profile switch before mutating SIM state. */
sealed class StkSafetyError(val message: String) {
    data object ActiveCallInProgress : StkSafetyError("Cannot switch eSIM profile during an active call")
    data class InvalidIccid(val iccid: String) : StkSafetyError("Invalid ICCID (expected 18-22 ASCII digits): $iccid")
    data object DeviceLocked : StkSafetyError("Device is locked with a secure keyguard; cannot navigate STK UI")
    data class DangerousTarget(val label: String) : StkSafetyError("Target label matched destructive keyword blacklist: $label")
    data class Timeout(val atStep: StkSwitchStep) : StkSafetyError("STK eSIM switch timed out at step $atStep")
}

/** Input parameters describing a requested remote STK eSIM switch. */
data class StkSwitchConfig(
    val targetIccid: String,
    val targetLabel: String = targetIccid,
    val simSlot: Int = 0,
    val subId: Int = -1,
    val timeoutMs: Long = DEFAULT_TIMEOUT_MS,
    val hasActiveCall: Boolean = false,
    val isDeviceLocked: Boolean = false,
    val wasScreenInteractive: Boolean = false,
) {
    companion object {
        const val DEFAULT_TIMEOUT_MS: Long = 45_000L
    }
}

/** Single shell command associated with a step in the switch plan. */
data class StkShellCommand(
    val step: StkSwitchStep,
    val command: String,
    val description: String,
)

/**
 * Pure Kotlin state machine and shell command plan for guarded remote STK eSIM switching
 * (adapted from PhoneLink's `StkProfileSwitcher.java`).
 *
 * Flow: wake screen -> open SIM info -> open STK/SIM Toolkit -> select target profile
 * -> sleep screen (if originally off) -> verify target ICCID registered.
 */
object StkProfileSwitchPlan {
    private val DANGEROUS_KEYWORDS = listOf(
        "delete", "remove", "erase", "download", "add", "install", "reset",
        "format", "overwrite", "clear", "wipe", "edit", "rename", "lock", "disable",
        "pin", "puk",
        "删除", "移除", "卸载", "下载", "添加", "新增", "重置", "格式化", "覆盖", "清空",
        "恢复出厂", "编辑", "重命名", "修改", "锁定", "关闭disable",
    )

    val ALLOWED_PACKAGES: Set<String> = setOf(
        "com.android.stk",
        "com.android.phone",
        "com.android.settings",
    )

    fun isValidIccid(iccid: String): Boolean {
        val trimmed = iccid.trim()
        return trimmed.length in 18..22 && trimmed.all { it in '0'..'9' }
    }

    fun containsDangerousKeyword(text: String?): Boolean {
        if (text.isNullOrBlank()) return false
        val lower = text.lowercase(Locale.ROOT)
        return DANGEROUS_KEYWORDS.any { lower.contains(it) }
    }

    fun validate(config: StkSwitchConfig): StkSafetyError? {
        if (config.hasActiveCall) return StkSafetyError.ActiveCallInProgress
        if (config.isDeviceLocked) return StkSafetyError.DeviceLocked
        if (!isValidIccid(config.targetIccid)) return StkSafetyError.InvalidIccid(config.targetIccid)
        if (containsDangerousKeyword(config.targetLabel)) {
            return StkSafetyError.DangerousTarget(config.targetLabel)
        }
        return null
    }

    /**
     * Generates the ordered shell command plan for an approved [config].
     * Throws [IllegalArgumentException] if [validate] fails.
     */
    fun buildShellCommands(config: StkSwitchConfig): List<StkShellCommand> {
        val err = validate(config)
        require(err == null) { err!!.message }

        val commands = mutableListOf(
            StkShellCommand(
                step = StkSwitchStep.WAKE_SCREEN,
                command = "input keyevent KEYCODE_WAKEUP",
                description = "Wake screen before launching SIM/STK settings",
            ),
            StkShellCommand(
                step = StkSwitchStep.WAKE_SCREEN,
                command = "wm dismiss-keyguard",
                description = "Dismiss unsecured swipe keyguard",
            ),
            StkShellCommand(
                step = StkSwitchStep.OPEN_SIM_INFO,
                command = buildSimInfoCommand(config.simSlot, config.subId),
                description = "Open SIM slot ${config.simSlot} info page",
            ),
            StkShellCommand(
                step = StkSwitchStep.OPEN_STK,
                command = "am start -n com.android.stk/.StkMain",
                description = "Open SIM Toolkit / eSIM manager",
            ),
            StkShellCommand(
                step = StkSwitchStep.SELECT_PROFILE,
                command = "uiautomator dump /dev/null # select exact ICCID ${config.targetIccid.trim()} -> Enable -> Refresh",
                description = "Select target ICCID ${config.targetIccid.trim()} via guarded UI tree matching",
            ),
            StkShellCommand(
                step = StkSwitchStep.SLEEP_SCREEN,
                command = "input keyevent KEYCODE_HOME",
                description = "Return to launcher home screen",
            ),
        )
        if (!config.wasScreenInteractive) {
            commands.add(
                StkShellCommand(
                    step = StkSwitchStep.SLEEP_SCREEN,
                    command = "input keyevent KEYCODE_SLEEP",
                    description = "Restore screen sleep state",
                ),
            )
        }
        commands.add(
            StkShellCommand(
                step = StkSwitchStep.VERIFY_ICCID,
                command = "dumpsys isub | grep -F ${config.targetIccid.trim()}",
                description = "Verify target ICCID is active and registered",
            ),
        )
        return commands
    }

    private fun buildSimInfoCommand(simSlot: Int, subId: Int): String =
        if (subId > 0) {
            "am start -a android.settings.NETWORK_OPERATOR_SETTINGS --ei android.provider.extra.SUB_ID $subId"
        } else {
            "am start -a android.settings.NETWORK_OPERATOR_SETTINGS --ei slot_id $simSlot"
        }
}

/** Step-by-step state machine with strict safety and timeout guards. */
class StkSwitchStateMachine(
    val config: StkSwitchConfig,
    private val clockMs: () -> Long = { System.currentTimeMillis() },
) {
    var currentStep: StkSwitchStep = StkSwitchStep.WAKE_SCREEN
        private set

    var lastError: StkSafetyError? = null
        private set

    var startedAtMs: Long = clockMs()
        private set

    fun start(): StkSafetyError? {
        startedAtMs = clockMs()
        val error = StkProfileSwitchPlan.validate(config)
        if (error != null) {
            abort(error)
            return error
        }
        currentStep = StkSwitchStep.WAKE_SCREEN
        lastError = null
        return null
    }

    fun isTimedOut(): Boolean =
        currentStep != StkSwitchStep.COMPLETED &&
            currentStep != StkSwitchStep.ABORTED &&
            (clockMs() - startedAtMs) >= config.timeoutMs

    fun advance(): StkSwitchStep {
        if (currentStep == StkSwitchStep.COMPLETED || currentStep == StkSwitchStep.ABORTED) {
            return currentStep
        }
        if (isTimedOut()) {
            abort(StkSafetyError.Timeout(currentStep))
            return currentStep
        }
        currentStep = when (currentStep) {
            StkSwitchStep.WAKE_SCREEN -> StkSwitchStep.OPEN_SIM_INFO
            StkSwitchStep.OPEN_SIM_INFO -> StkSwitchStep.OPEN_STK
            StkSwitchStep.OPEN_STK -> StkSwitchStep.SELECT_PROFILE
            StkSwitchStep.SELECT_PROFILE -> StkSwitchStep.SLEEP_SCREEN
            StkSwitchStep.SLEEP_SCREEN -> StkSwitchStep.VERIFY_ICCID
            StkSwitchStep.VERIFY_ICCID -> StkSwitchStep.COMPLETED
            StkSwitchStep.COMPLETED -> StkSwitchStep.COMPLETED
            StkSwitchStep.ABORTED -> StkSwitchStep.ABORTED
        }
        return currentStep
    }

    fun verifyIccid(observedIccid: String?): Boolean {
        if (currentStep != StkSwitchStep.VERIFY_ICCID) return false
        if (isTimedOut()) {
            abort(StkSafetyError.Timeout(currentStep))
            return false
        }
        val matched = observedIccid?.trim() == config.targetIccid.trim()
        if (matched) {
            currentStep = StkSwitchStep.COMPLETED
        }
        return matched
    }

    fun abort(error: StkSafetyError) {
        lastError = error
        currentStep = StkSwitchStep.ABORTED
    }
}
