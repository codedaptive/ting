// codechi:test zut
use super::fresh_asked;
use serde_json::json;

#[test]
fn only_boolean_true_requests_freshness() {
    for (args, expected) in [
        (json!({"fresh": true}), true),
        (json!({"fresh": false}), false),
        (json!({}), false),
        (json!({"fresh": "true"}), false),
        (json!({"fresh": 1}), false),
        (json!({"fresh": null}), false),
    ] {
        assert_eq!(fresh_asked(args.as_object().unwrap()), expected, "args {args}");
    }
}
