//! `STORE_SCHEMA_VERSION`: the version of the store's own format.

/// The version of the tables `store_schema` declares. A change to them raises this and adds a PersistenceKit
/// `Migration` to the declaration; the Kit replays pending migrations on the writer's `open`. Version 2 adds
/// `synthesis_inputs` (`synthesis_inputs_migration`); version 3 adds the BM25 count tables `search_lengths` and
/// `search_terms` (`search_counts_migration`); version 4 adds the overlay tables `path_tombstones`,
/// `edge_overrides`, `reference_overrides` (`overlay_migration`); version 5 adds the segment vocabulary
/// `name_segment_vocab` (`segment_vocab_migration`); version 6 drops the `search_terms` index on `file_path`
/// (`search_terms_file_index_migration`); version 7 adds `nodes.row_id`, equal to each row's SQLite rowid, and its
/// unique index (`node_row_id_migration`); version 8 replaces the composite `unresolved_refs` indexes with partial
/// indexes over pending and failed rows, and drops the two `edges` indexes no read's plan uses,
/// `idx_edges_source_kind` and `idx_edges_provenance` (`index_layout_migration`); version 9 adds
/// `unresolved_refs.copy_ordinal`, the ordinal an overlay's copy of a base reference answers at
/// (`reference_copy_ordinal_migration`, which also clears an overlay that holds a reference override).
/// Version 10 adds the nullable declaration level on files.
pub const STORE_SCHEMA_VERSION: i32 = 10;
