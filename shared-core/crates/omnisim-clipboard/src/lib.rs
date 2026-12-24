// OmniSIM Bridge Source-Available Noncommercial License
// Copyright (c) 2026 choicenew. All rights reserved.
// See LICENSE in the repository root for full terms.

//! Optional cross-device clipboard sync and bounded history module.
//!
//! Zero external dependencies. When disabled, incoming clipboard events are
//! ignored without storing history or impacting core calling/SMS flows.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClipboardEntry {
    pub id: String,
    pub text: String,
    pub source_device_id: String,
    pub ts_ms: u64,
    pub sensitive: bool,
}

#[derive(Debug, Clone)]
pub struct ClipboardHistory {
    pub enabled: bool,
    pub ignore_sensitive: bool,
    pub max_entries: usize,
    entries: Vec<ClipboardEntry>,
}

impl ClipboardHistory {
    pub fn new(enabled: bool, max_entries: usize) -> Self {
        Self {
            enabled,
            ignore_sensitive: true,
            max_entries: max_entries.max(1),
            entries: Vec::new(),
        }
    }

    /// Accepts a clipboard update if enabled, non-empty, not sensitive (when filtered),
    /// and not an immediate duplicate of the most recent entry.
    pub fn push(&mut self, entry: ClipboardEntry) -> bool {
        if !self.enabled || entry.text.is_empty() {
            return false;
        }
        if self.ignore_sensitive && entry.sensitive {
            return false;
        }
        if let Some(last) = self.entries.last() {
            if last.text == entry.text {
                return false;
            }
        }
        if self.entries.len() >= self.max_entries {
            self.entries.remove(0);
        }
        self.entries.push(entry);
        true
    }

    pub fn latest(&self) -> Option<&ClipboardEntry> {
        self.entries.last()
    }

    pub fn list(&self) -> &[ClipboardEntry] {
        &self.entries
    }

    pub fn clear(&mut self) {
        self.entries.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(id: &str, text: &str, sensitive: bool) -> ClipboardEntry {
        ClipboardEntry {
            id: id.to_string(),
            text: text.to_string(),
            source_device_id: "iphone-1".to_string(),
            ts_ms: 1_000,
            sensitive,
        }
    }

    #[test]
    fn disabled_clipboard_ignores_updates() {
        let mut h = ClipboardHistory::new(false, 10);
        assert!(!h.push(entry("1", "hello", false)));
        assert!(h.list().is_empty());
    }

    #[test]
    fn enabled_clipboard_dedups_filters_sensitive_and_bounds_history() {
        let mut h = ClipboardHistory::new(true, 2);
        assert!(h.push(entry("1", "first", false)));
        assert!(!h.push(entry("2", "first", false))); // immediate duplicate
        assert!(!h.push(entry("3", "secret-pw", true))); // sensitive filtered
        assert!(h.push(entry("4", "second", false)));
        assert!(h.push(entry("5", "third", false))); // evicts "first"
        assert_eq!(h.list().len(), 2);
        assert_eq!(h.latest().unwrap().text, "third");
        assert_eq!(h.list()[0].text, "second");

        h.clear();
        assert!(h.list().is_empty());
    }
}
