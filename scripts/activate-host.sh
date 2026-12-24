#!/usr/bin/env sh
# OmniSIM Bridge Source-Available Noncommercial License
# Copyright (c) 2026 choicenew. All rights reserved.
# Noncommercial use only. Commercial rights reserved exclusively to choicenew.
# See LICENSE in the repository root for full terms.
#
# USB adb helper for preparing an Android SIM-holder device running `app.tether`
# and inspecting OmniSIM Bridge daemon/app status.

set -eu

PKG="${OMNISIM_ANDROID_PKG:-app.tether}"
LISTENER_COMPONENT="${PKG}/.notify.OmniNotificationListenerService"
API_URL="${OMNISIM_API_URL:-http://127.0.0.1:8787}"

log() {
    printf '[omnisim-activate] %s\n' "$*"
}

if ! command -v adb >/dev/null 2>&1; then
    log "ERROR: adb not found in PATH. Install Android platform-tools first."
    exit 1
fi

log "Checking connected USB/ADB devices..."
DEVICES="$(adb devices | awk 'NR>1 && $2=="device" {print $1}')"
if [ -z "$DEVICES" ]; then
    log "ERROR: no authorized ADB device found. Enable USB debugging and accept the prompt."
    exit 1
fi
log "Connected device(s): $(printf '%s' "$DEVICES" | tr '\n' ' ')"

log "Checking if package ${PKG} is installed..."
if ! adb shell pm path "$PKG" >/dev/null 2>&1; then
    log "WARNING: package ${PKG} is not installed yet."
    log "Install debug APK with: adb install -r OmniSIM-Android-debug.apk"
    exit 0
fi

log "Granting POST_NOTIFICATIONS (Android 13+, ignored on older releases)..."
adb shell pm grant "$PKG" android.permission.POST_NOTIFICATIONS 2>/dev/null || true

log "Whitelisting ${PKG} from Doze / battery restrictions..."
adb shell dumpsys deviceidle whitelist "+${PKG}" >/dev/null 2>&1 || true
adb shell appops set "$PKG" RUN_ANY_IN_BACKGROUND allow >/dev/null 2>&1 || true

log "Enabling notification listener access hint..."
log "Run manually if needed:"
log "  adb shell cmd notification allow_listener ${LISTENER_COMPONENT}"
log "Or enable it on-device under Settings -> Special app access -> Notification access -> OmniSIM/Tether."

log "Useful status commands:"
log "  App process:     adb shell pidof ${PKG}"
log "  Watchdog jobs:   adb shell dumpsys jobscheduler | grep -A 5 ${PKG}"
log "  Exit reasons:    adb shell dumpsys activity exit-info ${PKG}"
log "  Daemon health:   curl -fsS ${API_URL}/healthz"
log "  Daemon state:    curl -fsS ${API_URL}/v1/state"
