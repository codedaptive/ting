/// Its value is the base index's content revision the overlay was built against, in decimal.
/// `LayeredStore::create` and `LayeredStore::write_batch_pinned` (or any
/// `write_batch_with_metadata` that carries it, as sync's overlay build does) write it; `MetadataWrites::set_metadata`
/// on a `LayeredStore` refuses it. `LayeredStore::clear_overlay_removing` removes it, and so does
/// `reference_copy_ordinal_migration` on an overlay it clears.
pub const BASE_CONTENT_REVISION_KEY: &str = "base_content_revision";

/// Present while an index copied in from a sibling has not finished its catch-up (server spec rule 55): its answers
/// name the sibling's state until then. Its value is the stamp it was set at, in milliseconds since the epoch, in
/// decimal. `Store::mark_copied_in` writes it; the first finished job deletes it (`Store::finish_index_job`,
/// `Store::finish_index_job_removing`), as does `Store::record_caught_up`.
pub const COPIED_IN_KEY: &str = "copied_in";

/// Present while an index job has started and not finished (server spec rule 56); its value is the start stamp in
/// milliseconds since the epoch, in decimal. `Store::begin_index_job` writes it in the job's first write;
/// `Store::finish_index_job` deletes it in the same write that raises the write count (`WRITE_COUNT_KEY`).
pub const INDEX_INCOMPLETE_KEY: &str = "index_incomplete";

/// Its value is the revision the index was last brought up to date at (server spec rules 11 and 52). The index
/// crate re-exports it (crates/index/src/git_state/indexed_at_commit_key.rs) and its builds and syncs write the
/// value; the store reads it for `LayerStamps` and refuses a removal list that names it.
pub const INDEXED_AT_COMMIT_KEY: &str = "indexed_at_commit";

/// Marks a store file as an index: a base layer, which holds its own rows and nothing hidden. Nothing
/// writes it: a file without `LAYER_KIND_KEY` is an index too.
pub const LAYER_KIND_INDEX: &str = "index";

/// Its value is `LAYER_KIND_INDEX` for an index or `LAYER_KIND_OVERLAY` for an overlay over one. `LayeredStore::create`
/// writes `LAYER_KIND_OVERLAY`; nothing writes `LAYER_KIND_INDEX`, so an index is a file without the key or with that
/// value.
pub const LAYER_KIND_KEY: &str = "layer_kind";

/// Marks a store file as an overlay: a layer whose rows, tombstones and overrides apply over a base index.
/// `LayeredStore::create` writes it.
pub const LAYER_KIND_OVERLAY: &str = "overlay";

/// The kit id of the store's `SchemaDeclaration`. PersistenceKit keeps one version per kit id in
/// `_storagekit_migrations`, so this name is how a reader finds the version of the file it opened.
pub const STORE_KIT_ID: &str = "tessera.store";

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
pub const STORE_SCHEMA_VERSION: i32 = 9;

/// Its value is the number of index jobs (cold build, sync, catch-up, fold) finished on this index, in decimal
/// (server spec rule 52). It starts at 0 and an index without the row reads 0. `Store::finish_index_job` raises it by
/// one in the same write as the job's finishing rows; `Store::write_count` reads it.
pub const WRITE_COUNT_KEY: &str = "write_count";
