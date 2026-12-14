/// Its value is the base index's content revision the overlay was built against, in decimal.
/// `LayeredStore::create` and `LayeredStore::write_batch_pinned` (or any
/// `write_batch_with_metadata` that carries it, as sync's overlay build does) write it; `MetadataWrites::set_metadata`
/// on a `LayeredStore` refuses it. `LayeredStore::clear_overlay_removing` removes it, and so does
/// `reference_copy_ordinal_migration` on an overlay it clears.
pub const BASE_CONTENT_REVISION_KEY: &str = "base_content_revision";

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
