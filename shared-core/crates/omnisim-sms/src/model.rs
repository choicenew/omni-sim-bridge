//! Multi-SIM SMS message model.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SmsMessage {
    pub sim_slot: u8,
    pub sender: String,
    pub body: String,
    pub ts_ms: u64,
    pub node_id: String,
    pub msg_id: String,
}

impl SmsMessage {
    pub fn new(
        sim_slot: u8,
        sender: impl Into<String>,
        body: impl Into<String>,
        ts_ms: u64,
        node_id: impl Into<String>,
        msg_id: impl Into<String>,
    ) -> Self {
        Self {
            sim_slot,
            sender: sender.into(),
            body: body.into(),
            ts_ms,
            node_id: node_id.into(),
            msg_id: msg_id.into(),
        }
    }

    /// Returns a normalized sender string for cross-node comparison (trimmed, ASCII-lowercased).
    pub fn normalized_sender(&self) -> String {
        self.sender.trim().to_ascii_lowercase()
    }

    /// Returns a normalized body string for cross-node comparison (trimmed).
    pub fn normalized_body(&self) -> String {
        self.body.trim().to_string()
    }
}
