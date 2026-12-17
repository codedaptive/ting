// codechi:test zit
use super::config_property::config_property;
use crate::liquid::json::parse_json;
use crate::liquid::json::JsonKind;

#[test]
fn lookup_uses_decoded_keys_and_the_last_duplicate_value() {
    let values = parse_json(&r#"{"include":1,"include":2,"\ud800":3}"#.encode_utf16().collect::<Vec<_>>(), false).unwrap();
    let root = &values.last().unwrap().kind;
    assert_eq!(values[config_property(root, "include").unwrap()].kind, JsonKind::Number("2".into()));
    assert_eq!(config_property(root, "missing"), None);
}

#[test]
fn arrays_and_primitives_have_no_named_config_properties() {
    for text in ["[]", "null", "false", "0", "\"include\""] {
        let values = parse_json(&text.encode_utf16().collect::<Vec<_>>(), false).unwrap();
        assert_eq!(config_property(&values.last().unwrap().kind, "include"), None);
    }
}
