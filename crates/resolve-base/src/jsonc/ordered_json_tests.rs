// codechi:test zit
//! `OrderedJson` keeps object order, last value of a repeated key, and reads like JSON.

use super::OrderedJson;

fn parse(text: &str) -> OrderedJson {
    serde_json::from_str(text).unwrap()
}

#[test]
fn object_entries_keep_file_order() {
    let v = parse(r#"{"require": "./a.cjs", "import": "./a.mjs", "alpha": 1}"#);
    let keys: Vec<&str> = v
        .entries()
        .unwrap()
        .iter()
        .map(|(k, _)| k.as_str())
        .collect();
    assert_eq!(keys, ["require", "import", "alpha"]);
}

#[test]
fn a_repeated_key_keeps_its_first_position_and_last_value() {
    let v = parse(r#"{"a": 1, "b": 2, "a": 3}"#);
    assert_eq!(
        v.entries().unwrap()[0],
        ("a".to_string(), OrderedJson::Number(3.0))
    );
    assert_eq!(v.entries().unwrap().len(), 2);
}

#[test]
fn values_read_back_by_type() {
    let v = parse(r#"{"s": "x", "l": ["a", 1, null, true], "o": {"k": 1.5}, "n": null}"#);
    assert_eq!(v.get("s").and_then(OrderedJson::as_str), Some("x"));
    assert_eq!(
        v.get("l").and_then(OrderedJson::as_array).map(<[_]>::len),
        Some(4)
    );
    assert!(v.get("o").unwrap().is_object() && !v.get("l").unwrap().is_object());
    assert_eq!(v.get("n"), Some(&OrderedJson::Null));
    assert_eq!(v.get("missing"), None);
    assert_eq!(v.get("s").unwrap().get("x"), None);
    assert_eq!(v.get("s").and_then(OrderedJson::as_array), None);
}
