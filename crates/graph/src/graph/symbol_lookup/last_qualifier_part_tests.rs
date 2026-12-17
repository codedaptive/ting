// codechi:test zut
//! `last_qualifier_part`.

use crate::graph::symbol_lookup::last_qualifier_part;

#[test]
fn the_last_part_drops_an_arity() {
    assert_eq!(last_qualifier_part("crate::a::run"), "run");
    assert_eq!(last_qualifier_part("pkg/mod.Fn"), "Fn");
    assert_eq!(last_qualifier_part("app:start/0"), "app:start");
    assert_eq!(last_qualifier_part("start/0"), "start");
    assert_eq!(last_qualifier_part("::"), "::");
}
