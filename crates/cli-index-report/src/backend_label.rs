//! `backend_label`: the storage backend `status` names.

/// The MCP status's wording for the backend: the store is PersistenceKit on SQLite opened asking for WAL mode, and search has a
/// sidecar or answers by LIKE and fuzzy matching only. The text's `Backend:` line and the JSON's `backend` share it.
pub(super) fn backend_label(search_sidecar: bool) -> &'static str {
    if search_sidecar {
        "PersistenceKit (SQLite) — full WAL + search sidecar"
    } else {
        "PersistenceKit (SQLite) — full WAL, no search sidecar (LIKE and fuzzy search only)"
    }
}
