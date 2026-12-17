// codechi:test zut
use super::backend_label::backend_label;

#[test]
fn names_the_sidecar_or_the_limited_search() {
    assert_eq!(backend_label(true), "PersistenceKit (SQLite) — full WAL + search sidecar");
    assert_eq!(backend_label(false), "PersistenceKit (SQLite) — full WAL, no search sidecar (LIKE and fuzzy search only)");
}
