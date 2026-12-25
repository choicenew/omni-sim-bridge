//! OmniSIM Bridge Source-Available Noncommercial License.
//! Copyright (c) 2026 choicenew. All rights reserved.
//!
//! Zero-dependency cross-device app notification model, allow/block package
//! filtering, body redaction, time-window deduplication, aggregation hub,
//! and quick-reply routing back to the originating device.

use std::collections::{HashMap, HashSet};
use std::fmt;

/// Cross-device representation of an app notification captured from a device
/// (e.g. via Android `NotificationListenerService`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppNotification {
    pub id: String,
    pub package_name: String,
    pub app_label: String,
    pub title: String,
    pub text: String,
    pub ts_ms: u64,
    pub source_device_id: String,
    pub can_reply: bool,
    pub reply_key: Option<String>,
}

impl AppNotification {
    pub fn new(
        id: impl Into<String>,
        package_name: impl Into<String>,
        app_label: impl Into<String>,
        title: impl Into<String>,
        text: impl Into<String>,
        ts_ms: u64,
        source_device_id: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            package_name: package_name.into(),
            app_label: app_label.into(),
            title: title.into(),
            text: text.into(),
            ts_ms,
            source_device_id: source_device_id.into(),
            can_reply: false,
            reply_key: None,
        }
    }

    pub fn with_reply(mut self, reply_key: impl Into<String>) -> Self {
        let key = reply_key.into();
        if !key.trim().is_empty() {
            self.can_reply = true;
            self.reply_key = Some(key);
        }
        self
    }
}

/// Errors produced when routing a quick reply through [`NotificationHub`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NotifyError {
    NotFound,
    NotReplyable,
    EmptyReplyText,
}

impl fmt::Display for NotifyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            NotifyError::NotFound => write!(f, "notification not found"),
            NotifyError::NotReplyable => write!(f, "notification does not support inline reply"),
            NotifyError::EmptyReplyText => write!(f, "reply text must not be empty"),
        }
    }
}

impl std::error::Error for NotifyError {}

/// Routed quick-reply command targeting the originating device's reply action.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotificationReply {
    pub notification_id: String,
    pub reply_key: String,
    pub text: String,
    pub source_device_id: String,
    pub replier_device_id: String,
    pub ts_ms: u64,
}

/// Filters which notifications should be forwarded and optionally redacts body text.
#[derive(Debug, Clone, Default)]
pub struct NotificationFilter {
    /// If non-empty, only notifications whose `package_name` is in this set are forwarded.
    pub allowlist: HashSet<String>,
    /// Notifications whose `package_name` is in this set are always blocked.
    pub blocklist: HashSet<String>,
    /// When true, `apply_redaction` replaces `text` with `"Content hidden"`.
    pub redact_body: bool,
}

impl NotificationFilter {
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns true if `notif` passes blocklist and allowlist checks.
    pub fn should_forward(&self, notif: &AppNotification) -> bool {
        if self.blocklist.contains(&notif.package_name) {
            return false;
        }
        if !self.allowlist.is_empty() && !self.allowlist.contains(&notif.package_name) {
            return false;
        }
        true
    }

    /// Returns a cloned notification with body redacted when `redact_body` is enabled.
    pub fn apply_redaction(&self, notif: &AppNotification) -> AppNotification {
        let mut out = notif.clone();
        if self.redact_body {
            out.text = "Content hidden".to_string();
        }
        out
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct DedupKey {
    package_name: String,
    title: String,
    text: String,
}

/// Deduplicates identical `(package_name, title, text)` notifications across devices
/// within a configurable `window_ms` time window.
#[derive(Debug, Clone)]
pub struct NotificationDeduplicator {
    window_ms: u64,
    seen: HashMap<DedupKey, Vec<u64>>,
    accepted: Vec<AppNotification>,
}

impl NotificationDeduplicator {
    pub fn new(window_ms: u64) -> Self {
        Self {
            window_ms,
            seen: HashMap::new(),
            accepted: Vec::new(),
        }
    }

    /// Returns true if an identical notification was already seen within `window_ms`.
    pub fn is_duplicate(&self, notif: &AppNotification) -> bool {
        let key = DedupKey {
            package_name: notif.package_name.trim().to_string(),
            title: notif.title.trim().to_string(),
            text: notif.text.trim().to_string(),
        };
        if let Some(timestamps) = self.seen.get(&key) {
            return timestamps
                .iter()
                .any(|&ts| notif.ts_ms.abs_diff(ts) <= self.window_ms);
        }
        false
    }

    /// Inserts `notif` if it is not a duplicate within `window_ms`.
    /// Returns `true` when newly accepted, `false` when deduplicated.
    pub fn insert(&mut self, notif: AppNotification) -> bool {
        if self.is_duplicate(&notif) {
            return false;
        }
        let key = DedupKey {
            package_name: notif.package_name.trim().to_string(),
            title: notif.title.trim().to_string(),
            text: notif.text.trim().to_string(),
        };
        self.seen.entry(key).or_default().push(notif.ts_ms);
        self.accepted.push(notif);
        true
    }

    pub fn accepted(&self) -> &[AppNotification] {
        &self.accepted
    }

    pub fn len(&self) -> usize {
        self.accepted.len()
    }

    pub fn is_empty(&self) -> bool {
        self.accepted.is_empty()
    }
}

/// Direction in which aggregated notifications flow across devices.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotifyDirection {
    /// Default: spare SIM holder / hotspot forwards notifications to the daily primary phone.
    ToPrimary,
    /// Car Mode: primary phone (iOS & Android) forwards notifications to the hotspot device
    /// so it acts as a large smartband / dashboard screen.
    ToHotspot,
    /// Both directions allowed simultaneously.
    Bidirectional,
}

impl NotifyDirection {
    pub fn as_wire(self) -> &'static str {
        match self {
            NotifyDirection::ToPrimary => "to_primary",
            NotifyDirection::ToHotspot => "to_hotspot",
            NotifyDirection::Bidirectional => "bidirectional",
        }
    }

    pub fn from_wire(value: &str) -> Self {
        match value.trim().to_ascii_lowercase().as_str() {
            "to_hotspot" | "car_mode" | "smartband" => NotifyDirection::ToHotspot,
            "bidirectional" | "both" => NotifyDirection::Bidirectional,
            _ => NotifyDirection::ToPrimary,
        }
    }
}

/// Car Mode configuration allowing a hotspot device to become a large smartband
/// receiving notifications from both iOS and Android primary devices.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CarModeConfig {
    pub enabled: bool,
    pub direction: NotifyDirection,
    pub hotspot_device_id: Option<String>,
    pub accept_ios: bool,
    pub accept_android: bool,
}

impl Default for CarModeConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            direction: NotifyDirection::ToPrimary,
            hotspot_device_id: None,
            accept_ios: true,
            accept_android: true,
        }
    }
}

impl CarModeConfig {
    /// Enables Car Mode on the given hotspot device, automatically switching
    /// notification aggregation direction to [`NotifyDirection::ToHotspot`].
    pub fn enable_for_hotspot(&mut self, hotspot_device_id: impl Into<String>) {
        self.enabled = true;
        self.direction = NotifyDirection::ToHotspot;
        self.hotspot_device_id = Some(hotspot_device_id.into());
    }

    /// Disables Car Mode and restores the default [`NotifyDirection::ToPrimary`].
    pub fn disable(&mut self) {
        self.enabled = false;
        self.direction = NotifyDirection::ToPrimary;
    }

    /// Returns the effective target device id for a notification originating from `source_os`
    /// (`"ios"` / `"android"`). Returns `None` if Car Mode filters out that OS.
    pub fn route_target<'a>(
        &'a self,
        source_os: &str,
        primary_device_id: &'a str,
    ) -> Option<&'a str> {
        let os = source_os.trim().to_ascii_lowercase();
        let os_allowed = match os.as_str() {
            "ios" => self.accept_ios,
            "android" => self.accept_android,
            _ => true,
        };
        if !os_allowed {
            return None;
        }
        if self.enabled && matches!(self.direction, NotifyDirection::ToHotspot | NotifyDirection::Bidirectional) {
            return self.hotspot_device_id.as_deref().or(Some(primary_device_id));
        }
        Some(primary_device_id)
    }
}

/// Multi-device notification aggregator with filtering, time-window deduplication,
/// dismissal sync, Car Mode direction routing, and quick-reply routing back to the
/// originating device.
#[derive(Debug, Clone)]
pub struct NotificationHub {
    pub filter: NotificationFilter,
    pub car_mode: CarModeConfig,
    seen: HashMap<DedupKey, Vec<u64>>,
    items: Vec<AppNotification>,
}

impl Default for NotificationHub {
    fn default() -> Self {
        Self::new(NotificationFilter::new())
    }
}

impl NotificationHub {
    pub fn new(filter: NotificationFilter) -> Self {
        Self {
            filter,
            car_mode: CarModeConfig::default(),
            seen: HashMap::new(),
            items: Vec::new(),
        }
    }

    /// Filters, optionally redacts, deduplicates within `window_ms`, and stores `notif`.
    /// Returns `true` if the notification was accepted into the hub.
    pub fn ingest(&mut self, notif: AppNotification, window_ms: u64) -> bool {
        if !self.filter.should_forward(&notif) {
            return false;
        }
        let processed = self.filter.apply_redaction(&notif);
        let key = DedupKey {
            package_name: processed.package_name.trim().to_string(),
            title: processed.title.trim().to_string(),
            text: processed.text.trim().to_string(),
        };
        if let Some(timestamps) = self.seen.get(&key) {
            if timestamps
                .iter()
                .any(|&ts| processed.ts_ms.abs_diff(ts) <= window_ms)
            {
                return false;
            }
        }
        self.seen.entry(key).or_default().push(processed.ts_ms);
        self.items.push(processed);
        true
    }

    /// Dismisses a notification by `notification_id`. Returns `true` if removed.
    pub fn dismiss(&mut self, notification_id: &str) -> bool {
        let before = self.items.len();
        self.items.retain(|n| n.id != notification_id);
        self.items.len() != before
    }

    /// Returns all currently active aggregated notifications.
    pub fn list(&self) -> &[AppNotification] {
        &self.items
    }

    /// Routes an inline quick reply back to the originating `source_device_id`.
    pub fn route_reply(
        &self,
        notification_id: &str,
        text: &str,
        replier_device_id: &str,
        now_ms: u64,
    ) -> Result<NotificationReply, NotifyError> {
        let trimmed = text.trim();
        if trimmed.is_empty() {
            return Err(NotifyError::EmptyReplyText);
        }
        let notif = self
            .items
            .iter()
            .find(|n| n.id == notification_id)
            .ok_or(NotifyError::NotFound)?;

        if !notif.can_reply {
            return Err(NotifyError::NotReplyable);
        }
        let Some(ref reply_key) = notif.reply_key else {
            return Err(NotifyError::NotReplyable);
        };
        if reply_key.trim().is_empty() {
            return Err(NotifyError::NotReplyable);
        }

        Ok(NotificationReply {
            notification_id: notif.id.clone(),
            reply_key: reply_key.clone(),
            text: trimmed.to_string(),
            source_device_id: notif.source_device_id.clone(),
            replier_device_id: replier_device_id.to_string(),
            ts_ms: now_ms,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(id: &str, pkg: &str, title: &str, text: &str, ts_ms: u64, dev: &str) -> AppNotification {
        AppNotification::new(id, pkg, "App", title, text, ts_ms, dev)
    }

    #[test]
    fn filter_respects_allowlist_and_blocklist() {
        let mut filter = NotificationFilter::new();
        filter.allowlist.insert("com.tencent.mm".into());
        filter.allowlist.insert("com.bank.app".into());
        filter.blocklist.insert("com.bank.app".into());

        assert!(filter.should_forward(&sample("1", "com.tencent.mm", "Hi", "Msg", 1, "a")));
        assert!(!filter.should_forward(&sample("2", "com.bank.app", "Alert", "100", 1, "a")));
        assert!(!filter.should_forward(&sample("3", "com.ads.noise", "Sale", "50%", 1, "a")));
    }

    #[test]
    fn filter_redacts_body_when_enabled() {
        let mut filter = NotificationFilter::new();
        filter.redact_body = true;

        let orig = sample("1", "com.bank.app", "Transfer", "Code 482910", 1000, "phone-a");
        let redacted = filter.apply_redaction(&orig);
        assert_eq!(redacted.title, "Transfer");
        assert_eq!(redacted.text, "Content hidden");
        assert_eq!(orig.text, "Code 482910");
    }

    #[test]
    fn deduplicator_collapses_cross_device_duplicates_within_window() {
        let mut dedup = NotificationDeduplicator::new(15_000);
        let n1 = sample("1", "org.telegram.messenger", "Alice", "On my way", 100_000, "phone-a");
        let n2 = sample("2", "org.telegram.messenger", "Alice", "On my way", 108_000, "tablet-b");
        let n3 = sample("3", "org.telegram.messenger", "Alice", "On my way", 130_000, "phone-a");
        let n4 = sample("4", "org.telegram.messenger", "Bob", "On my way", 108_000, "tablet-b");

        assert!(dedup.insert(n1));
        assert!(!dedup.insert(n2));
        assert!(dedup.insert(n3));
        assert!(dedup.insert(n4));
        assert_eq!(dedup.len(), 3);
    }

    #[test]
    fn hub_aggregates_dismisses_and_routes_quick_reply() {
        let mut filter = NotificationFilter::new();
        filter.blocklist.insert("com.spam.app".into());
        let mut hub = NotificationHub::new(filter);

        let wechat = sample("n-1", "com.tencent.mm", "Mom", "Dinner at 7?", 1_000, "android-sim")
            .with_reply("sbn-key-wx-1");
        let wechat_dup =
            sample("n-2", "com.tencent.mm", "Mom", "Dinner at 7?", 5_000, "tablet-wifi")
                .with_reply("sbn-key-wx-2");
        let spam = sample("n-3", "com.spam.app", "Promo", "Buy now", 2_000, "android-sim");
        let alert = sample("n-4", "com.bank.app", "Security", "New login", 3_000, "android-sim");

        assert!(hub.ingest(wechat, 10_000));
        assert!(!hub.ingest(wechat_dup, 10_000));
        assert!(!hub.ingest(spam, 10_000));
        assert!(hub.ingest(alert, 10_000));
        assert_eq!(hub.list().len(), 2);

        // Quick reply routes back to originating device with reply_key intact.
        let reply = hub
            .route_reply("n-1", "  Sounds great!  ", "windows-desk", 8_000)
            .unwrap();
        assert_eq!(reply.notification_id, "n-1");
        assert_eq!(reply.reply_key, "sbn-key-wx-1");
        assert_eq!(reply.text, "Sounds great!");
        assert_eq!(reply.source_device_id, "android-sim");
        assert_eq!(reply.replier_device_id, "windows-desk");
        assert_eq!(reply.ts_ms, 8_000);

        // Error cases
        assert_eq!(
            hub.route_reply("n-1", "   ", "windows-desk", 8_000),
            Err(NotifyError::EmptyReplyText)
        );
        assert_eq!(
            hub.route_reply("n-4", "Ok", "windows-desk", 8_000),
            Err(NotifyError::NotReplyable)
        );
        assert_eq!(
            hub.route_reply("missing", "Ok", "windows-desk", 8_000),
            Err(NotifyError::NotFound)
        );

        // Dismissal removes active notification
        assert!(hub.dismiss("n-1"));
        assert!(!hub.dismiss("n-1"));
        assert_eq!(hub.list().len(), 1);
        assert_eq!(
            hub.route_reply("n-1", "Too late", "windows-desk", 9_000),
            Err(NotifyError::NotFound)
        );
    }

    #[test]
    fn car_mode_routes_ios_and_android_to_hotspot() {
        let mut hub = NotificationHub::default();
        assert_eq!(hub.car_mode.direction, NotifyDirection::ToPrimary);
        assert_eq!(hub.car_mode.route_target("ios", "iphone-main"), Some("iphone-main"));

        hub.car_mode.enable_for_hotspot("hotspot-car-band");
        assert_eq!(hub.car_mode.direction, NotifyDirection::ToHotspot);
        assert_eq!(hub.car_mode.route_target("ios", "iphone-main"), Some("hotspot-car-band"));
        assert_eq!(hub.car_mode.route_target("android", "pixel-main"), Some("hotspot-car-band"));

        hub.car_mode.accept_ios = false;
        assert_eq!(hub.car_mode.route_target("ios", "iphone-main"), None);
        assert_eq!(hub.car_mode.route_target("android", "pixel-main"), Some("hotspot-car-band"));

        hub.car_mode.disable();
        assert_eq!(hub.car_mode.direction, NotifyDirection::ToPrimary);
    }
}
