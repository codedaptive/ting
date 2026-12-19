// codechi:test zut
use super::render_index_sync::render_index_sync;
use cli_support::ASCII_GLYPHS;
use serde_json::{Value, json};
use server_core::protocol::QueuePlace::*;

#[test]
fn sync_follows_the_facts() {
    for (place, line, expected) in [
        (Queued { jobs_ahead: 0, cold_builds_ahead: 0 }, "[i] Index sync: queued, 0 jobs ahead\n",
            json!({"fileCount":1, "indexSync":{"state":"queued","queuePlace":0}})),
        (Queued { jobs_ahead: 1, cold_builds_ahead: 0 }, "[i] Index sync: queued, 1 job ahead\n",
            json!({"fileCount":1, "indexSync":{"state":"queued","queuePlace":1}})),
        (Running, "[i] Index sync: running\n", json!({"fileCount":1, "indexSync":{"state":"running"}})),
        (NotQueued, "", json!({"fileCount":1})),
        (OlderFormat, "", json!({"fileCount":1})),
    ] {
        let mut text = b"facts\n".to_vec();
        render_index_sync(&place, false, &ASCII_GLYPHS, &mut text).unwrap();
        assert_eq!(String::from_utf8(text).unwrap(), format!("facts\n{line}"));
        let mut report = br#"{"fileCount":1}"#.to_vec();
        render_index_sync(&place, true, &ASCII_GLYPHS, &mut report).unwrap();
        assert_eq!(serde_json::from_slice::<Value>(&report).unwrap(), expected);
    }
}
