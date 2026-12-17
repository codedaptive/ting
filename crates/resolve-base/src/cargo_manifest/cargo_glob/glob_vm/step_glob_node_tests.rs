// codechi:test zit
use super::super::CargoGlob;

#[test]
fn cargo_glob_captures_are_numbered_in_source_order_across_deferred_groups() {
    // Oracle 4.0.7 emits (a(b))(c)\\2\\3 for this pattern, with capture 2 inside the first deferred body.
    let glob = CargoGlob::new(r"(a(b))(c)\2\3*").unwrap();
    assert!(glob.is_match("abcbc"));
    assert!(!glob.is_match("abcab"));
}
