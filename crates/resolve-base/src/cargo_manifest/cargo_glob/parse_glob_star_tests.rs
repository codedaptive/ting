// codechi:test zit
use super::CargoGlob;

#[test]
fn cargo_glob_globstar_does_not_enter_hidden_segments() {
    // Oracle: crates/**/inner accepts crates/a/inner and rejects crates/.a/inner.
    let glob = CargoGlob::new("crates/**/inner").unwrap();
    assert!(glob.is_match("crates/a/inner"));
    assert!(!glob.is_match("crates/.a/inner"));
}
