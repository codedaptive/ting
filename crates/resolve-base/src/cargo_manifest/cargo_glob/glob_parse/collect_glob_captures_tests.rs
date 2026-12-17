// codechi:test zit
use super::super::CargoGlob;

#[test]
fn cargo_glob_duplicate_named_captures_require_disjoint_alternatives() {
    // Oracle 4.0.7 + non-unicode JS RegExp: disjoint duplicate names compile; simultaneous ones yield /$^/.
    let glob = CargoGlob::new(r"((?<n>a)|(?<n>b))\k<n>*").unwrap();
    assert!(glob.is_match("aa"));
    assert!(glob.is_match("bb"));
    assert!(!glob.is_match("ab"));
    assert!(!glob.is_match("ba"));
    assert!(!CargoGlob::new("(?<n>a)(?<n>b)*").unwrap().is_match("ab"));
}
