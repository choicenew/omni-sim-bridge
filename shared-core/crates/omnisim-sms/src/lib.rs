//! Zero-dependency multi-SIM SMS model, cross-node deduplication,
//! EN/ZH/FA OTP extraction, and JSON backup serializer/deserializer.

pub mod backup;
pub mod dedup;
pub mod model;
pub mod otp;

pub use backup::{deserialize_backup, serialize_backup, BackupError};
pub use dedup::{SmsDeduplicator, DEFAULT_DEDUP_WINDOW_MS};
pub use model::SmsMessage;
pub use otp::extract_otp;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dedup_across_nodes_and_time_windows() {
        let mut dedup = SmsDeduplicator::new(30_000);
        let m1 = SmsMessage::new(0, "+15551234567", "Your code is 482910", 100_000, "node-a", "1");
        let same_node_retry =
            SmsMessage::new(0, "+15551234567", "Your code is 482910", 100_500, "node-a", "1");
        let cross_node_dup =
            SmsMessage::new(0, " +15551234567 ", "Your code is 482910", 125_000, "node-b", "99");
        let different_slot =
            SmsMessage::new(1, "+15551234567", "Your code is 482910", 125_000, "node-b", "100");
        let outside_window =
            SmsMessage::new(0, "+15551234567", "Your code is 482910", 200_000, "node-b", "101");

        assert!(dedup.insert(m1));
        assert!(!dedup.insert(same_node_retry));
        assert!(!dedup.insert(cross_node_dup));
        assert!(dedup.insert(different_slot));
        assert!(dedup.insert(outside_window));
        assert_eq!(dedup.len(), 3);
    }

    #[test]
    fn otp_extraction_english_chinese_persian() {
        assert_eq!(
            extract_otp("Your verification code is 482910. Do not share it."),
            Some("482910".to_string())
        );
        assert_eq!(
            extract_otp("4921 is your Google OTP."),
            Some("4921".to_string())
        );
        assert_eq!(
            extract_otp("【微信】您的验证码是：653821，5分钟内有效。"),
            Some("653821".to_string())
        );
        assert_eq!(
            extract_otp("登录动态码 901234，请勿泄露"),
            Some("901234".to_string())
        );
        assert_eq!(
            extract_otp("کد تایید شما: ۷۳۹۲۰۴"),
            Some("739204".to_string())
        );
        assert_eq!(
            extract_otp("کد ورود: 128945"),
            Some("128945".to_string())
        );
        assert_eq!(extract_otp("Hey, are we still meeting at 5pm?"), None);
    }

    #[test]
    fn backup_json_round_trip_with_escapes_and_unicode() {
        let msgs = vec![
            SmsMessage::new(
                0,
                "+15550001111",
                "Line1\nLine2 \"quoted\" \\backslash\\ 验证码:123456",
                1_700_000_000_000,
                "node-a",
                "msg-1",
            ),
            SmsMessage::new(
                1,
                "Bank",
                "کد تایید شما: ۴۸۲۹۱۰\t✅",
                1_700_000_005_000,
                "node-b",
                "msg-2",
            ),
        ];

        let json = serialize_backup(&msgs);
        let restored = deserialize_backup(&json).unwrap();
        assert_eq!(restored, msgs);

        // Empty array round-trip
        assert_eq!(deserialize_backup(&serialize_backup(&[])).unwrap(), vec![]);

        // Malformed JSON rejection
        assert!(deserialize_backup("not json").is_err());
        assert!(deserialize_backup(r#"[{"sim_slot":0}]"#).is_err());
    }

    #[test]
    fn backup_json_handles_utf16_surrogate_pairs_and_unknown_fields() {
        let raw = r#"[{"sim_slot":0,"sender":"App","body":"Hi \uD83D\uDE00","ts_ms":42,"node_id":"n1","msg_id":"m1","extra":{"ignored":true}}]"#;
        let parsed = deserialize_backup(raw).unwrap();
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].body, "Hi 😀");
    }
}
