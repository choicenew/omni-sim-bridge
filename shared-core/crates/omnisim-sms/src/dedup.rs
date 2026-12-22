//! Cross-node SMS deduplication store (matching Madoka multi-node dedup).

use std::collections::{HashMap, HashSet};

use crate::model::SmsMessage;

/// Default time window for treating identical `(sim_slot, sender, body)` SMS
/// received on different nodes as duplicates (60 seconds).
pub const DEFAULT_DEDUP_WINDOW_MS: u64 = 60_000;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct ContentKey {
    sim_slot: u8,
    sender: String,
    body: String,
}

/// Deduplicates SMS messages both within a single node (by `(node_id, msg_id)`)
/// and across multiple nodes (by `(sim_slot, normalized_sender, normalized_body)` within `window_ms`).
#[derive(Debug, Clone)]
pub struct SmsDeduplicator {
    window_ms: u64,
    seen_ids: HashSet<(String, String)>,
    seen_content: HashMap<ContentKey, Vec<u64>>,
    messages: Vec<SmsMessage>,
}

impl Default for SmsDeduplicator {
    fn default() -> Self {
        Self::new(DEFAULT_DEDUP_WINDOW_MS)
    }
}

impl SmsDeduplicator {
    pub fn new(window_ms: u64) -> Self {
        Self {
            window_ms,
            seen_ids: HashSet::new(),
            seen_content: HashMap::new(),
            messages: Vec::new(),
        }
    }

    /// Returns true if `msg` is already considered a duplicate.
    pub fn is_duplicate(&self, msg: &SmsMessage) -> bool {
        if self
            .seen_ids
            .contains(&(msg.node_id.clone(), msg.msg_id.clone()))
        {
            return true;
        }
        let key = ContentKey {
            sim_slot: msg.sim_slot,
            sender: msg.normalized_sender(),
            body: msg.normalized_body(),
        };
        if let Some(timestamps) = self.seen_content.get(&key) {
            return timestamps
                .iter()
                .any(|&ts| msg.ts_ms.abs_diff(ts) <= self.window_ms);
        }
        false
    }

    /// Attempts to insert `msg`. Returns `true` if accepted as new, `false` if duplicate.
    pub fn insert(&mut self, msg: SmsMessage) -> bool {
        if self.is_duplicate(&msg) {
            return false;
        }
        self.seen_ids
            .insert((msg.node_id.clone(), msg.msg_id.clone()));
        let key = ContentKey {
            sim_slot: msg.sim_slot,
            sender: msg.normalized_sender(),
            body: msg.normalized_body(),
        };
        self.seen_content.entry(key).or_default().push(msg.ts_ms);
        self.messages.push(msg);
        true
    }

    pub fn messages(&self) -> &[SmsMessage] {
        &self.messages
    }

    pub fn len(&self) -> usize {
        self.messages.len()
    }

    pub fn is_empty(&self) -> bool {
        self.messages.is_empty()
    }

    pub fn clear(&mut self) {
        self.seen_ids.clear();
        self.seen_content.clear();
        self.messages.clear();
    }
}
