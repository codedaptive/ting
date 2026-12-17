// codechi:test zit
use super::{utf16_parse_fixture::SOURCE, PositionLayer, WalkSource};

#[test]
fn zut_deref_reads_the_original_text_and_value_is_copy_and_clone() {
    let source = WalkSource { text: SOURCE, layer: PositionLayer::identity() };
    let copied = source;
    let cloned = source.clone();
    assert_eq!(source.len(), 38);
    assert_eq!(&source[0..3], "con");
    assert_eq!(&copied[0..3], "con");
    assert_eq!(&cloned[0..3], "con");
}
