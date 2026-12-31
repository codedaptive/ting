// codechi:test zit
use super::{group_text, TagOccurrence};

#[test]
fn reads_a_group_or_none() {
    let units: Vec<u16> = "render 'caf\u{e9}'".encode_utf16().collect();
    let occurrence = TagOccurrence { index: 0, len: 13, groups: vec![Some((0, 6)), Some((8, 12)), None], text_end: 13 };
    assert_eq!(group_text(&units, &occurrence, 0).as_deref(), Some("render"));
    assert_eq!(group_text(&units, &occurrence, 1).as_deref(), Some("caf\u{e9}"));
    assert_eq!(group_text(&units, &occurrence, 2), None);
    assert_eq!(group_text(&units, &occurrence, 3), None);
}
