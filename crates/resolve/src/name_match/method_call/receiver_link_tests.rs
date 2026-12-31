// codechi:test zut
//! The link a dotted receiver is named after.

use super::receiver_link::receiver_link;

#[test]
fn the_last_link_or_a_constants_owner() {
    assert_eq!(receiver_link("builder.tokeniser"), "tokeniser");
    assert_eq!(receiver_link("cache"), "cache");
    assert_eq!(receiver_link("Phase.CONTROLLERS"), "Phase");
    assert_eq!(receiver_link("Foo.INSTANCE_2"), "Foo");
    assert_eq!(receiver_link("table.Columns"), "Columns");
    assert_eq!(receiver_link("a.B"), "B");
    assert_eq!(receiver_link("CONST"), "CONST");
}
