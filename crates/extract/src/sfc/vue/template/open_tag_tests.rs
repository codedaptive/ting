// codechi:test zit
use super::{OpenTag, TagAttr};

#[test]
fn compares_by_every_field() {
    let tag = OpenTag { name: "p".into(), attrs: vec![TagAttr { name: "v-pre".into(), value: None }], close: 9, self_closing: false };
    assert_eq!(tag.clone(), tag);
    assert_ne!(OpenTag { self_closing: true, ..tag.clone() }, tag);
}
