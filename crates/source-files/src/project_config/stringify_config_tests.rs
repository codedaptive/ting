// codechi:test zit
use super::stringify_config::stringify_config;
use crate::liquid::json::parse_json;
use crate::liquid::json::JsonKind;

fn stringify(text: &str) -> String {
    let values = parse_json(&text.encode_utf16().collect::<Vec<_>>(), false).unwrap();
    stringify_config(&values, values.len() - 1)
}

#[test]
fn pretty_prints_nested_containers_with_javascript_property_order_and_duplicate_semantics() {
    assert_eq!(stringify(r#"{"z":{"b":1,"2":false,"b":2},"a":[{},[],null],"0":"x"}"#), concat!(
        "{\n  \"0\": \"x\",\n  \"z\": {\n    \"2\": false,\n    \"b\": 2\n  },\n",
        "  \"a\": [\n    {},\n    [],\n    null\n  ]\n}\n"
    ));
}

#[test]
fn numbers_use_javascript_double_precision_zero_and_exponent_thresholds() {
    assert_eq!(stringify("[9007199254740993,-0,1.0,1e400,-1e400,1e-7,1e-6,1e20,1e21]"), concat!(
        "[\n  9007199254740992,\n  0,\n  1,\n  null,\n  null,\n  1e-7,\n",
        "  0.000001,\n  100000000000000000000,\n  1e+21\n]\n"
    ));
}

#[test]
fn escaped_utf16_keys_and_values_survive_and_paired_surrogates_become_unicode() {
    assert_eq!(stringify(r#"{"\ud800":"\udc00","pair":"\ud83d\ude00"}"#), "{\n  \"\\ud800\": \"\\udc00\",\n  \"pair\": \"😀\"\n}\n");
}

#[test]
fn deep_objects_and_arrays_remain_structurally_intact() {
    let text = format!("{}0{}", "{\"deep\":[".repeat(1024), "]}".repeat(1024));
    let pretty = stringify(&text);
    let values = parse_json(&pretty.encode_utf16().collect::<Vec<_>>(), false).unwrap();
    assert_eq!(values.iter().filter(|value| matches!(value.kind, JsonKind::Object(_))).count(), 1024);
    assert_eq!(values.iter().filter(|value| matches!(value.kind, JsonKind::Array(_))).count(), 1024);
    assert_eq!(values[0].kind, JsonKind::Number("0".into()));
}
