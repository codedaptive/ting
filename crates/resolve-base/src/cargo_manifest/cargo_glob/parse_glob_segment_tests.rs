// codechi:test zit
use super::CargoGlob;

#[test]
fn cargo_glob_full_length_nesting_uses_heap_continuations() {
    // Oracle: 1,000 nested captures + '*' accept a and reject b. The identical syntax at the 65536-unit
    // limit makes V8 throw on execution; the arena/VM evaluates it without a Rust stack overflow.
    let pattern = format!("{}a{}*", "(".repeat(32767), ")".repeat(32767));
    assert_eq!(pattern.encode_utf16().count(), 65536);
    let glob = CargoGlob::new(&pattern).unwrap();
    assert!(glob.is_match("a"));
    assert!(!glob.is_match("b"));
}
