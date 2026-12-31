// codechi:test zit
use serde_json::{json, Value};

use super::extract_extensions::extract_extensions;
use super::project_config_test_support::language_map;
use crate::liquid::json::parse_json;
use crate::liquid::json::JsonValue;
use ::shared::Language;

fn arena(value: &Value) -> Vec<JsonValue> {
    parse_json(&value.to_string().encode_utf16().collect::<Vec<_>>(), false).unwrap()
}

#[test]
fn warns_with_the_raw_key_and_javascript_value_and_skips_invalid_entries() {
    let mut warnings = Vec::new();
    assert_eq!(extract_extensions(&arena(&json!({"extensions": {
        " .d.ts ": "typescript", " .FOO ": ["typescript", null, {"x": 1}], ".ok": "cfquery"
    }})), &mut warnings), language_map(&[(".ok", Language::Cfquery)]));
    assert_eq!(warnings, [
        "Ignoring extension mapping in ccting.json: \" .d.ts \" is not a valid file extension",
        "Ignoring extension \" .FOO \" in ccting.json: \"typescript,,[object Object]\" is not a supported language",
    ]);
}

#[test]
fn absent_or_non_object_maps_are_silent() {
    for parsed in [json!({}), json!({"extensions": []}), json!({"extensions": null})] {
        let mut warnings = Vec::new();
        assert!(extract_extensions(&arena(&parsed), &mut warnings).is_empty());
        assert!(warnings.is_empty());
    }
}

#[test]
fn a_normalized_collision_keeps_the_last_valid_mapping_in_file_order() {
    let mut warnings = Vec::new();
    let parsed: Value = serde_json::from_str(r#"{"extensions":{".FOO":"go"," foo ":"lua","FOO":"unknown"}}"#).unwrap();
    assert_eq!(extract_extensions(&arena(&parsed), &mut warnings), language_map(&[(".foo", Language::Lua)]));
    assert_eq!(warnings, ["Ignoring extension \"FOO\" in ccting.json: \"unknown\" is not a supported language"]);
}
