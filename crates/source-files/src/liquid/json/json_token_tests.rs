// codechi:test zut
use super::JsonToken;

#[test]
fn tokens_compare_by_kind_and_content() {
    assert_eq!(JsonToken::String(vec![0x61]), JsonToken::String(vec![0x61]));
    assert_ne!(JsonToken::Number("0".into()), JsonToken::Number("1".into()));
    assert_ne!(JsonToken::True, JsonToken::False);
}
