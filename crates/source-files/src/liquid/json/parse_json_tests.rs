// codechi:test zit
use super::{parse_json, JsonKind, JsonValue};

fn u(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}

fn ok(text: &str, jsonc: bool) -> bool {
    parse_json(&u(text), jsonc).is_some()
}

/// The value at `at` with its children written out, each followed by `@offset`.
fn shape(values: &[JsonValue], at: usize) -> String {
    let offset = values[at].offset;
    match &values[at].kind {
        JsonKind::Object(props) => {
            let inner: Vec<String> =
                props.iter().map(|(k, v)| format!("{}:{}", String::from_utf16_lossy(k), shape(values, *v))).collect();
            format!("{{{}}}@{offset}", inner.join(","))
        }
        JsonKind::Array(items) => {
            format!("[{}]@{offset}", items.iter().map(|i| shape(values, *i)).collect::<Vec<_>>().join(","))
        }
        JsonKind::String(s) => format!("'{}'@{offset}", String::from_utf16_lossy(s)),
        JsonKind::Number(n) => format!("{n}@{offset}"),
        JsonKind::Bool(b) => format!("{b}@{offset}"),
        JsonKind::Null => format!("null@{offset}"),
    }
}

fn root_shape(text: &str, jsonc: bool) -> Option<String> {
    parse_json(&u(text), jsonc).map(|values| shape(&values, values.len() - 1))
}

#[test]
fn reads_nested_values_with_offsets_and_the_root_last() {
    assert_eq!(
        root_shape(r#"{"a": [1, {"b": null}], "c": "x", "d": {}, "e": []}"#, false).as_deref(),
        Some("{a:[1@7,{b:null@16}@10]@6,c:'x'@29,d:{}@39,e:[]@48}@0")
    );
    assert_eq!(root_shape(" true ", false).as_deref(), Some("true@1"));
    assert_eq!(root_shape("\u{e9}", false), None);
    assert_eq!(root_shape("[\"\u{1F600}\", 2]", false).as_deref(), Some("['\u{1F600}'@1,2@7]@0"));
}

#[test]
fn keeps_duplicate_keys_in_order() {
    assert_eq!(root_shape(r#"{"a": 1, "a": 2}"#, false).as_deref(), Some("{a:1@6,a:2@14}@0"));
}

#[test]
fn the_fork_s_trailing_comma_case_reads_with_jsonc_only() {
    // extraction.test.ts: 'reads a JSON template with trailing commas, which Shopify accepts in theme JSON'.
    let text = "// a note\n{\"sections\": {\"main\": {\"type\": \"main-product\",}, \"hero\": {\"type\": \"hero\"},}, \"order\": [\"main\", \"hero\",],}";
    assert!(ok(text, true));
    assert!(!ok(text, false));
    assert!(!ok(r#"{"a": 1,}"#, false));
    assert!(!ok("[1,]", false));
}

#[test]
fn the_fork_s_malformed_cases_fail() {
    // extraction.test.ts: 'links nothing from a JSON template with a missing brace / an unclosed comment / a
    // missing comma'.
    assert!(!ok(r#"{"sections": {"main": {"type": "main-product"}}"#, true));
    assert!(!ok(r#"/* saved by the editor {"sections": {"main": {"type": "main-product"}}}"#, true));
    assert!(!ok(r#"{"sections": {"main": {"type": "main-product"} "hero": {"type": "hero"}}}"#, true));
}

#[test]
fn every_other_error_npm_jsonc_parser_reports_fails() {
    for bad in [
        "", "  ", "/* only a comment */", "{}{}", "{} 1", "[1 2]", "{\"a\" 1}", "{\"a\":}", "{a: 1}", "{1: 1}", "{,}",
        "[,]", "[1,,2]", "{\"a\":1,,}", "{\"a\":1", "[1", "]", "}", ":", ",", "{'a': 1}", "[01]", "[1.]", "[\"a\nb\"]",
        "[\"a\tb\"]", "[\"\\x\"]", "[0x10]", "[+1]", "[NaN]", "[undefined]", "\u{feff}{}", "{\u{a0}}", "{\u{b}}",
    ] {
        assert!(!ok(bad, true), "{bad:?}");
    }
}

#[test]
fn json_parse_mode_reads_strict_json() {
    assert!(ok(r#"{"name": "Header", "settings": [{"id": "x", "default": -1.5e2}]}"#, false));
    assert!(!ok(r#"{"name": "Header" /* c */}"#, false));
    assert!(!ok("{\"name\": \"Header\"} // c", false));
}

#[test]
fn a_lone_surrogate_escape_reads() {
    assert!(ok(r#"{"sections": {"a": {"type": "x\udc00"}}}"#, true));
}

#[test]
fn no_nesting_depth_overflows_it() {
    let deep = format!("{}{}", "[".repeat(200_000), "]".repeat(200_000));
    let values = parse_json(&u(&deep), false).unwrap();
    assert_eq!(values.len(), 200_000);
    assert!(!ok(&"[".repeat(200_000), true));
}
