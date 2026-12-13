//! `BULK_WINDOW_INDEXES`: the indexes `Store::with_bulk_index_window` drops for a full resolve run.

/// The non-unique indexes a full resolve run maintains row by row and no read it makes looks up: the run inserts
/// edges and deletes and parks `unresolved_refs` rows by row id (`Store::persist_resolve_batch`), so each of these
/// costs a write per row and saves no read. `Store::with_bulk_index_window` drops them for the run.
///
/// Why each index left out stays:
/// - Edges by source seek the unique constraint's index (`sqlite_autoindex_edges_1`).
/// - The pending keyset reads `idx_unresolved_pending_id`.
/// - `references_from` reads `idx_unresolved_from_name` mid-run, through
///   `StoreContext::get_unresolved_supertype_names` (`store_context_resolution.rs` in resolve-base), which the Swift
///   supertype chain calls during resolution (`SwiftTypes::swift_supertype_chain` in `swift_supertype_chain.rs` in
///   resolve). The fork drops its from_name index; Tessera's resolve reads this one.
/// - The `nodes`, `files` and `search_*` indexes stay: the run writes none of those tables.
///
/// The module-parked partials (`idx_unresolved_failed_module_name`, `idx_unresolved_failed_module_member`) are
/// dropped: parking maintains them and only sync's requeue (`requeue_retryable_parked_references`) reads them, never
/// the run. The fork keeps its module partials (4fdda779 `src/db/schema.sql:210, 215`, in neither bulk list).
///
/// While the window is open, the bare edge count (`Store::counts`, run at the end of a resolve run, and at the start
/// of the parallel one) scans another of the table's b-trees instead of `idx_edges_kind`: the same count, by another
/// plan. A file-scoped resolve (`pending_references_in_files_after`) can read `idx_unresolved_file_path`, so the window
/// is for the unscoped run.
///
/// Fork: 4fdda779 `src/db/index.ts`, `BULK_EDGE_INDEX_NAMES` and `BULK_REF_INDEX_NAMES`.
pub const BULK_WINDOW_INDEXES: [&str; 7] = [
    "idx_edges_target_kind",
    "idx_edges_kind",
    "idx_unresolved_name",
    "idx_unresolved_file_path",
    "idx_unresolved_failed_tail",
    "idx_unresolved_failed_module_name",
    "idx_unresolved_failed_module_member",
];
