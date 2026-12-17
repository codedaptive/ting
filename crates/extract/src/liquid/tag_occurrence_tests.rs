// codechi:test zut
use super::TagOccurrence;

#[test]
fn compares_by_every_field() {
    let a = TagOccurrence { index: 1, len: 2, groups: vec![Some((1, 2)), None], text_end: 9 };
    assert_eq!(a.clone(), a);
    assert_ne!(a, TagOccurrence { text_end: 8, ..a.clone() });
}
