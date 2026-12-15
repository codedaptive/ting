//! `store_schema`: the store's tables, indexes and migrations as a PersistenceKit `SchemaDeclaration`.

use persistence_kit::{ColumnDeclaration, Migration, SchemaDeclaration, SchemaOperation};

use super::edge_overrides_table::edge_overrides_table;
use super::edges_table::edges_table;
use super::files_table::files_table;
use super::index_layout_migration::index_layout_migration;
use super::name_segment_vocab_table::name_segment_vocab_table;
use super::node_row_id_migration::node_row_id_migration;
use super::nodes_table::nodes_table;
use super::overlay_migration::overlay_migration;
use super::path_tombstones_table::path_tombstones_table;
use super::project_metadata_table::project_metadata_table;
use super::reference_copy_ordinal_migration::reference_copy_ordinal_migration;
use super::reference_overrides_table::reference_overrides_table;
use super::search_counts_migration::search_counts_migration;
use super::search_lengths_table::search_lengths_table;
use super::search_terms_file_index_migration::search_terms_file_index_migration;
use super::search_terms_table::search_terms_table;
use super::segment_vocab_migration::segment_vocab_migration;
use super::store_indices::store_indices;
use super::store_kit_id::STORE_KIT_ID;
use super::store_schema_version::STORE_SCHEMA_VERSION;
use super::synthesis_inputs_migration::synthesis_inputs_migration;
use super::unresolved_refs_table::unresolved_refs_table;

/// The declaration the writer passes to `Storage::open`: eleven tables, `nodes`, `edges`, `files`,
/// `unresolved_refs`, `project_metadata`, `search_lengths`, `search_terms`, the overlay tables `path_tombstones`,
/// `edge_overrides` and `reference_overrides`, and the segment vocabulary `name_segment_vocab`, under `STORE_KIT_ID`
/// at `STORE_SCHEMA_VERSION`. Every column is `Int` or `Text`, so a reader that never calls `open` decodes every row
/// exactly (PersistenceKit reads an undeclared INTEGER as `Int` and TEXT as `Text`). Nine migrations: version 1 to 2
/// (`synthesis_inputs_migration`) adds `synthesis_inputs` in SQL: it is not a declared table, because it has a
/// foreign key to `files`, which the Kit cannot declare; version 2 to 3 (`search_counts_migration`) flags an index
/// with nodes for `Store::fill_search_counts` (the count tables themselves are declared); version 3 to 4
/// (`overlay_migration`) names the overlay tables, which are declared too; version 4 to 5
/// (`segment_vocab_migration`) names `name_segment_vocab`, also declared; version 5 to 6
/// (`search_terms_file_index_migration`) drops `idx_search_terms_file`, which `store_indices` does not declare;
/// version 6 to 7 (`node_row_id_migration`) adds `nodes.row_id`, filled from each row's SQLite rowid, with its
/// unique index `idx_nodes_row_id`; version 7 to 8 (`index_layout_migration`) drops the composite `unresolved_refs`
/// indexes that the partial indexes `store_indices` declares replace, and the two `edges` indexes no read's plan
/// uses; version 8 to 9 (`reference_copy_ordinal_migration`) adds the nullable `unresolved_refs.copy_ordinal`
/// and clears an overlay that holds a reference override. Version 10 adds files.test_level.
pub fn store_schema() -> SchemaDeclaration {
    SchemaDeclaration::new(
        STORE_KIT_ID,
        STORE_SCHEMA_VERSION,
        vec![
            nodes_table(),
            edges_table(),
            files_table(),
            unresolved_refs_table(),
            project_metadata_table(),
            search_lengths_table(),
            search_terms_table(),
            path_tombstones_table(),
            edge_overrides_table(),
            reference_overrides_table(),
            name_segment_vocab_table(),
        ],
    )
    .with_indices(store_indices())
    .with_migrations(vec![
        synthesis_inputs_migration(),
        search_counts_migration(),
        overlay_migration(),
        segment_vocab_migration(),
        search_terms_file_index_migration(),
        node_row_id_migration(),
        index_layout_migration(),
        reference_copy_ordinal_migration(),
        Migration {
            from_version: 9,
            to_version: 10,
            operations: vec![SchemaOperation::AddColumn {
                table: "files".into(),
                column: ColumnDeclaration::text("test_level").nullable(),
            }],
        },
    ])
}
