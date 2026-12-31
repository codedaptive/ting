// codechi:test zit
use super::CargoGlob;

#[test]
fn cargo_glob_negated_classes_exclude_slashes_but_not_dots() {
    // Oracle: [^a]* accepts .hidden but not / under dot:false.
    let glob = CargoGlob::new("crates/[^a]*").unwrap();
    assert!(glob.is_match("crates/.hidden"));
    assert!(!glob.is_match("crates//"));
}
