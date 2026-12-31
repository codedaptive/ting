// codechi:test zut
use super::has_markup::has_markup;

#[test]
fn a_closing_or_self_closing_tag_is_markup() {
    // 4fdda779 callback-synthesizer.ts:2609: `content.includes('</') || content.includes('/>')`.
    assert!(has_markup("<A/>"));
    assert!(has_markup("<a></a>"));
}

#[test]
fn comparisons_and_open_tags_alone_are_not() {
    assert!(!has_markup("a < b > c"));
    assert!(!has_markup("<Card>"));
}
