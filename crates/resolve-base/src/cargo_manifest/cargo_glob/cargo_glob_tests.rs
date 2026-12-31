// codechi:test zit
use super::CargoGlob;

#[test]
fn cargo_glob_keeps_the_equality_shortcut_even_for_invalid_regex_output() {
    // Oracle picomatch.test 139: exact pattern text matches, even for an unclosed brace.
    let glob = CargoGlob::new("crates/{alpha*").unwrap();
    assert!(glob.is_match("crates/{alpha*"));
    assert!(!glob.is_match("crates/{alphax"));
}
