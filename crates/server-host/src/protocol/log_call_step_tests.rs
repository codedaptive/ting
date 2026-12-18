// codechi:test zut
use super::log_call_step;
use serde_json::json;

#[test]
fn logs_one_timestamped_line_with_the_json_id() {
    for (now_ms, id, method, step, expected) in [
        (
            0,
            json!(1),
            "ccting/cliToolCall",
            "received",
            "[Ting daemon] 1970-01-01T00:00:00.000Z call 1 ccting/cliToolCall received\n",
        ),
        (
            86_401_023,
            json!("abc"),
            "tools/call",
            "answer",
            "[Ting daemon] 1970-01-02T00:00:01.023Z call \"abc\" tools/call answer\n",
        ),
    ] {
        let mut out = Vec::new();
        log_call_step(&mut out, now_ms, &id, method, step);
        assert_eq!(String::from_utf8(out).unwrap(), expected);
    }
}
