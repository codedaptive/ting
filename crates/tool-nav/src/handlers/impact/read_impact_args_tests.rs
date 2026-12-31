// codechi:test zut
use super::read_impact_args::read_impact_args;
use serde_json::{json, Value};

#[test]
fn format_is_text_json_or_refused() {
    // (case, arguments, expected)
    let cases: Vec<(&str, Value, Result<bool, String>)> = vec![
        ("absent", json!({"symbol": "s"}), Ok(false)),
        ("null", json!({"format": null}), Ok(false)),
        ("text", json!({"format": "text"}), Ok(false)),
        ("json", json!({"format": "json"}), Ok(true)),
        (
            "another string",
            json!({"format": "xml"}),
            Err("✗ format must be text or json, got \"xml\"".into()),
        ),
        (
            "upper case",
            json!({"format": "JSON"}),
            Err("✗ format must be text or json, got \"JSON\"".into()),
        ),
        (
            "empty string",
            json!({"format": ""}),
            Err("✗ format must be text or json, got \"\"".into()),
        ),
        (
            "a number",
            json!({"format": 3}),
            Err("✗ format must be text or json.".into()),
        ),
        (
            "a boolean",
            json!({"format": true}),
            Err("✗ format must be text or json.".into()),
        ),
    ];
    for (case, args, expected) in cases {
        assert_eq!(
            read_impact_args(args.as_object().unwrap()),
            expected,
            "{case}"
        );
    }
}
