pub(super) fn backend_label(search_sidecar_present: bool) -> &'static str {
    if search_sidecar_present {
        "PersistenceKit (SQLite) — full WAL + search sidecar"
    } else {
        "PersistenceKit (SQLite) — full WAL, no search sidecar (LIKE and fuzzy search only)"
    }
}
