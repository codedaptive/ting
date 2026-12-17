// codechi:test zut
//! The fork prints `JSON.stringify(value, null, 2)` and a newline: two-space indent, `": "`, empty containers as
//! `[]`/`{}`, and numbers as JavaScript spells them (`1`, not `1.0`; `1e+21`; `-0` as `0`; NaN and infinities as
//! `null`).

use super::print_graph_json;
use serde_json::{json, Value};

fn print(value: &Value) -> String {
    let mut out = Vec::new();
    print_graph_json(value, &mut out).unwrap();
    String::from_utf8(out).unwrap()
}

#[test]
fn nested_values_are_indented_two_spaces_a_level_in_key_order() {
    let value = json!({"symbol": "s", "list": [1, {"b": true, "a": null}], "empty": [], "none": {}});
    assert_eq!(
        print(&value),
        "{\n  \"symbol\": \"s\",\n  \"list\": [\n    1,\n    {\n      \"b\": true,\n      \"a\": null\n    }\n  ],\n  \"empty\": [],\n  \"none\": {}\n}\n"
    );
    assert_eq!(print(&json!([])), "[]\n");
    assert_eq!(print(&json!("x")), "\"x\"\n");
}

#[test]
fn numbers_print_as_javascript_prints_them() {
    for (number, text) in [
        (json!(20), "20"),
        (json!(-1), "-1"),
        (json!(0), "0"),
        (json!(2.0), "2"),
        (json!(-0.0), "0"),
        (json!(1.5), "1.5"),
        (json!(1e20), "100000000000000000000"),
        (json!(1e21), "1e+21"),
        (json!(-1e21), "-1e+21"),
        (json!(u64::MAX), "18446744073709552000"),
        (json!(f64::NAN), "null"),
        (json!(f64::INFINITY), "null"),
    ] {
        assert_eq!(print(&json!({"limit": number})), format!("{{\n  \"limit\": {text}\n}}\n"), "{text}");
    }
}

#[test]
fn strings_are_escaped_as_json_stringify_escapes_them() {
    assert_eq!(print(&json!("a \"q\" \\ \n\t\u{1} — é")), "\"a \\\"q\\\" \\\\ \\n\\t\\u0001 — é\"\n");
    assert_eq!(print(&json!({"k\"ey": 1})), "{\n  \"k\\\"ey\": 1\n}\n");
}
