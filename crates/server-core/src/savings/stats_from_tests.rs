// codechi:test zut
use super::stats_from;
use serde_json::json;

#[test]
fn stats_count_valid_records_in_a_half_open_period() {
    let log = r#"{"time":"1970-01-01T00:00:00Z","folder":"/old","baseline_tokens":9,"output_tokens":1}
{"time":"1970-01-01T00:00:01Z","folder":"/b","baseline_tokens":8,"output_tokens":2}
{"time":"1970-01-01T00:00:02Z","folder":"/a","baseline_tokens":1,"output_tokens":4}
not json
{"time":"bad","folder":"/c","baseline_tokens":9,"output_tokens":2}
{"time":"1970-01-01T00:00:03Z","folder":"/a","baseline_tokens":10,"output_tokens":2}
{"time":"1970-01-01T00:00:04Z","folder":"/late","baseline_tokens":8,"output_tokens":1}"#;
    assert_eq!(stats_from(log, 1, 4), json!({
        "since": "1970-01-01T00:00:01Z",
        "repositories": [
            {"folder":"/a", "answers":2, "tokens_saved":8},
            {"folder":"/b", "answers":1, "tokens_saved":6}
        ],
        "total": {"answers":3, "tokens_saved":14}
    }));
    assert_eq!(stats_from(log, 5, 6), json!({
        "since": "1970-01-01T00:00:05Z", "repositories": [], "total": {"answers":0,"tokens_saved":0}
    }));
}
