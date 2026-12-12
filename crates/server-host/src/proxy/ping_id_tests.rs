use super::is_ping_id;
use serde_json::json;

#[test]
fn ping_ids_require_a_string_with_the_reserved_prefix() {
    for (id, expected) in [
        (json!("ccting-ping-1"), true),
        (json!("ccting-ping-other"), true),
        (json!("other-ccting-ping-1"), false),
        (json!(1), false),
    ] {
        assert_eq!(is_ping_id(&id), expected, "{id}");
    }
}
