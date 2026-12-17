// codechi:test zut
use super::JsonKind;

#[test]
fn containers_hold_indices_and_compare_by_content() {
    let object = JsonKind::Object(vec![("a".encode_utf16().collect(), 0)]);
    assert_eq!(object.clone(), object);
    assert_ne!(JsonKind::Array(vec![0]), JsonKind::Array(vec![1]));
    assert_ne!(JsonKind::Number("1".into()), JsonKind::Number("1.0".into()));
}
