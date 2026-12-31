// codechi:test zut
use super::*;
#[test]
fn line_cost_counts_utf16_and_join_delimiters() {
    assert_eq!(room_for_lines(&["😀".into(), "a".into()]), 5);
}
