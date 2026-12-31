// codechi:test zut
use std::collections::HashSet;

use super::is_known_path::is_known_path;

#[test]
fn zut_known_path_exact_hit() {
    let known = HashSet::from(["src/a.ts".to_string()]);
    assert!(is_known_path(&known, "src/a.ts"));
}

#[test]
fn zut_known_path_backslash_query_matches_slashes() {
    let known = HashSet::from(["src/a.ts".to_string()]);
    assert!(is_known_path(&known, "src\\a.ts"));
}

#[test]
fn zut_known_path_miss() {
    let known = HashSet::from(["src/a.ts".to_string()]);
    assert!(!is_known_path(&known, "src/b.ts"));
}

#[test]
fn zut_known_path_backslash_query_misses() {
    let known = HashSet::from(["src/a.ts".to_string()]);
    assert!(!is_known_path(&known, "src\\b.ts"));
}

#[test]
fn zut_known_path_does_not_normalize_set_entries() {
    let known = HashSet::from(["src\\a.ts".to_string()]);
    assert!(!is_known_path(&known, "src/a.ts"));
}
