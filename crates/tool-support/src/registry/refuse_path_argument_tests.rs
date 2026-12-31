// codechi:test zut
use serde_json::{json, Map, Value};

use super::refuse_path_argument::refuse_path_argument;

fn refused(value: Value) -> Option<String> {
    let mut args = Map::new();
    args.insert("path".into(), value);
    refuse_path_argument(&args, "path").map(|r| {
        assert!(r.is_error);
        r.content[0].text.clone()
    })
}

#[test]
fn absent_null_and_strings_within_the_limit_pass() {
    assert!(refuse_path_argument(&Map::new(), "pattern").is_none());
    assert_eq!(refused(Value::Null), None);
    assert_eq!(refused(json!("src")), None);
    assert_eq!(refused(json!("é".repeat(4_096))), None);
}

#[test]
fn a_non_string_or_an_overlong_one_is_refused_in_the_forks_words() {
    assert_eq!(
        refused(json!(5)).as_deref(),
        Some("Error: path must be a string")
    );
    assert_eq!(
        refused(json!("😀".repeat(2_049))).as_deref(),
        Some("Error: path exceeds maximum length of 4096 characters (got 4098)")
    );
}
