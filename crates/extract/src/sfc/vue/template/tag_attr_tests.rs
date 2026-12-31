// codechi:test zut
use super::TagAttr;

#[test]
fn compares_by_name_and_value() {
    let attr = TagAttr { name: ":to".into(), value: Some(5..9) };
    assert_eq!(attr.clone(), attr);
    assert_ne!(TagAttr { value: None, ..attr.clone() }, attr);
}
