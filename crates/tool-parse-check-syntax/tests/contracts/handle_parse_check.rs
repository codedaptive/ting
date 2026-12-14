use tool_parse_check_syntax::xiu_parse_check::handle_parse_check;
use serde_json::json;

#[test]
fn zut_handle_parse_check() {
    let rows = [
        ("missing path", json!({"content": ""}), true, "Error: path must be a non-empty string"),
        ("empty path", json!({"path": "", "content": ""}), true, "Error: path must be a non-empty string"),
        ("missing content", json!({"path": "a.rs"}), true, "Error: content must be a string"),
        ("non-string content", json!({"path": "a.rs", "content": 42}), true, "Error: content must be a string"),
        ("valid with project path", json!({"projectPath": "/ignored", "path": "a.rs", "content": "fn main() {}\n"}), false, "{\"parses\":true}"),
    ];
    let failures: Vec<_> = rows.iter().filter_map(|(name, args, is_error, text)| {
        let result = handle_parse_check(args.as_object().unwrap(), None);
        let actual = (result.is_error, result.content.len(), result.content.first().map(|item| (item.kind.as_str(), item.text.as_str())));
        let expected = (*is_error, 1, Some(("text", *text)));
        (actual != expected).then(|| format!("{name}: expected {expected:?}, got {actual:?}"))
    }).collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn path_bound_counts_utf16_units_and_empty_content_is_valid() {
    let prefix = "😀".repeat(4998);
    for (suffix, error) in [("a.rs", false), ("aa.rs", true)] {
        let args = json!({"path":format!("{prefix}{suffix}"), "content":""});
        let result = handle_parse_check(args.as_object().unwrap(), None);
        assert_eq!(result.is_error, error);
        assert_eq!(result.content[0].text, if error {
            "Error: path exceeds maximum length of 10000 characters (got 10001)"
        } else {
            r#"{"parses":true}"#
        });
    }
}
