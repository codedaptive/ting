// codechi:test zut
use super::*;
#[test]
fn no_parts_produce_no_gap_or_source() {
    assert_eq!(join_parts_with_named_gaps("a", &[], &[], None), "");
}
