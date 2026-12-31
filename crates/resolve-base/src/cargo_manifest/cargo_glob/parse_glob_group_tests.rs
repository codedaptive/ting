// codechi:test zit
use super::CargoGlob;

#[test]
fn cargo_glob_group_captures_feed_numeric_backreferences() {
    // Oracle: (a)\1* accepts aa and rejects a1.
    let glob = CargoGlob::new(r"crates/(a)\1*").unwrap();
    assert!(glob.is_match("crates/aa"));
    assert!(!glob.is_match("crates/a1"));
}
