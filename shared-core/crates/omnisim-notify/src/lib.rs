//! OmniSIM Bridge Source-Available Noncommercial License.
//! Copyright (c) 2026 choicenew. All rights reserved.
//!
//! Zero-dependency cross-device app notification model, allow/block package
//! filtering, body redaction, and time-window deduplication.

use std::collections::{HashMap, HashSet};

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
        }
    }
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
        // Blocklist overrides allowlist.
        assert!(!filter.should_forward(&sample("2", "com.bank.app", "Alert", "100", 1, "a")));
        // Not in non-empty allowlist.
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
        assert!(dedup.insert(n3)); // outside 15s window
        assert!(dedup.insert(n4)); // different title
        assert_eq!(dedup.len(), 3);
    }
}
