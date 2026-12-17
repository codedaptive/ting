// codechi:test zit
use crate::liquid::json::parse_json;

use super::diagnostic_value_string::diagnostic_value_string;

#[test]
fn raw_values_use_javascript_string_coercion_not_json_serialization() {
    for (text, expected) in [
        (r#"" padded \"raw\" ""#, " padded \"raw\" "),
        ("null", "null"),
        ("true", "true"),
        (r#"{"x": 1}"#, "[object Object]"),
        (r#"["go", null, ["rust", "lua"], {"x": 1}]"#, "go,,rust,lua,[object Object]"),
        ("[]", ""),
        ("42", "42"),
        ("1e21", "1e+21"),
        ("1e-7", "1e-7"),
        ("-0.0", "0"),
    ] {
        let values = parse_json(&text.encode_utf16().collect::<Vec<_>>(), false).unwrap();
        assert_eq!(diagnostic_value_string(&values, values.len() - 1), expected);
    }
}

#[test]
fn nested_array_join_has_no_depth_limit_and_null_elements_stay_empty() {
    let text = format!("[null,{}\"lua\"{},null]", "[".repeat(4096), "]".repeat(4096));
    let values = parse_json(&text.encode_utf16().collect::<Vec<_>>(), false).unwrap();
    assert_eq!(diagnostic_value_string(&values, values.len() - 1), ",lua,");
}

#[test]
fn numeric_coercion_uses_double_precision_and_allows_overflow() {
    let text = "[9007199254740993,1e400,-0,0.000001]";
    let values = parse_json(&text.encode_utf16().collect::<Vec<_>>(), false).unwrap();
    assert_eq!(diagnostic_value_string(&values, values.len() - 1), "9007199254740992,Infinity,0,0.000001");
}
