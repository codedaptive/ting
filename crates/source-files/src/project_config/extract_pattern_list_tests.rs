// codechi:test zit
use serde_json::{json, Value};

use super::extract_pattern_list::extract_pattern_list;
use crate::liquid::json::parse_json;
use crate::liquid::json::JsonValue;

fn arena(value: &Value) -> Vec<JsonValue> {
    parse_json(&value.to_string().encode_utf16().collect::<Vec<_>>(), false).unwrap()
}

#[test]
fn each_non_array_field_has_the_forks_exact_warning() {
    for key in ["includeIgnored", "exclude", "include", "deprioritize"] {
        let mut warnings = Vec::new();
        assert!(extract_pattern_list(&arena(&json!({key: null})), key, &mut warnings).is_empty());
        assert_eq!(warnings, [format!(
            "Ignoring \"{key}\" in ccting.json: must be an array of gitignore-style patterns"
        )]);
    }
}

#[test]
fn each_invalid_entry_warns_with_an_except_for_deprioritize() {
    for (key, article) in [("includeIgnored", "an"), ("exclude", "an"), ("include", "an"), ("deprioritize", "a")] {
        let mut warnings = Vec::new();
        assert_eq!(extract_pattern_list(&arena(&json!({key: [42, "\u{feff}", "  x/  ", "x/"]})), key, &mut warnings), ["x/", "x/"]);
        assert_eq!(warnings, vec![format!(
            "Ignoring {article} \"{key}\" entry in ccting.json: every pattern must be a non-empty string"
        ); 2]);
    }
}

#[test]
fn an_absent_field_is_silent() {
    let mut warnings = Vec::new();
    assert!(extract_pattern_list(&arena(&json!({})), "include", &mut warnings).is_empty());
    assert!(warnings.is_empty());
}

#[test]
fn only_rust_string_output_loses_unpaired_units_not_the_other_entries() {
    let values = parse_json(&r#"{"include":[" \ud800/ ","ok/"]}"#.encode_utf16().collect::<Vec<_>>(), false).unwrap();
    let mut warnings = Vec::new();
    assert_eq!(extract_pattern_list(&values, "include", &mut warnings), ["\u{fffd}/", "ok/"]);
    assert!(warnings.is_empty());
}
