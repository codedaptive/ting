// codechi:test zit
//! `exports` values: strings, fallback arrays, and conditions read by tier then key order.

use super::export_targets::export_targets;
use crate::jsonc::OrderedJson;

fn targets(text: &str) -> Vec<String> {
    export_targets(&serde_json::from_str::<OrderedJson>(text).unwrap())
}

#[test]
fn a_string_and_a_fallback_array() {
    assert_eq!(targets(r#""./a.js""#), ["./a.js"]);
    assert_eq!(targets(r#"["./a.js", "./b.js"]"#), ["./a.js", "./b.js"]);
}

#[test]
fn resolving_conditions_come_first_then_others_then_types_each_in_key_order() {
    let text = r#"{"types": "./t.d.ts", "browser": "./b.js", "require": "./r.cjs", "import": "./i.mjs", "custom": "./c.js"}"#;
    assert_eq!(
        targets(text),
        ["./r.cjs", "./i.mjs", "./b.js", "./c.js", "./t.d.ts"]
    );
}

#[test]
fn nested_conditions_are_flattened_in_place() {
    let text = r#"{"import": {"types": "./i.d.ts", "default": "./i.js"}, "require": "./r.cjs"}"#;
    assert_eq!(targets(text), ["./i.js", "./i.d.ts", "./r.cjs"]);
}

#[test]
fn null_and_numbers_name_nothing() {
    assert!(targets("null").is_empty() && targets("3").is_empty() && targets("{}").is_empty());
}
