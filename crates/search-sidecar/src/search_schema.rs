//! `search_schema`: the sidecar's own tables as a PersistenceKit `SchemaDeclaration`.

use persistence_kit::{
    ColumnDeclaration as Col, IndexDeclaration, Migration, SchemaDeclaration, SchemaOperation,
    TableDeclaration,
};

use super::search_schema_version::SEARCH_KIT_ID;
use super::search_schema_version::SEARCH_SCHEMA_VERSION;

/// The declaration the writer passes to `Storage::open`. Every column is `Int` or `Text`, so a reader that never
/// calls `open` decodes every row exactly (as `Store::open_reader` relies on for the store):
/// - `search_docs(node_id, file_path, length, tier)`: one row per node posted since the last rebuild, live or
///   retired (`DocTier`); what a file's re-sync must retire, and the length the corpus totals subtract;
/// - `search_meta`: one row (`id` 1), the live corpus totals (docs/MOOT-KIT-ISSUES.md item 13), the tier generations,
///   the nullable store revision stamp and the nullable `stamp_basis` naming its counter (`SearchMeta`).
///
/// Migrations add the format-2 revision stamp, bring formats 1 and 2 to format 3, and add format 4's stamp basis.
/// The Kit skips an added column already present, a missing dropped table and a missing dropped column, so these
/// also work on a fresh file.
pub fn search_schema() -> SchemaDeclaration {
    SchemaDeclaration::new(
        SEARCH_KIT_ID,
        SEARCH_SCHEMA_VERSION,
        vec![docs_table(), meta_table()],
    )
    .with_migrations(vec![
        Migration {
            from_version: 1,
            to_version: 2,
            operations: vec![SchemaOperation::AddColumn {
                table: "search_meta".into(),
                column: store_revision_column(),
            }],
        },
        Migration {
            from_version: 2,
            to_version: 3,
            operations: vec![
                SchemaOperation::DropTable {
                    name: "search_terms".into(),
                },
                SchemaOperation::DropColumn {
                    table: "search_meta".into(),
                    column_name: "delta_pads".into(),
                },
            ],
        },
        Migration {
            from_version: 3,
            to_version: 4,
            operations: vec![SchemaOperation::AddColumn {
                table: "search_meta".into(),
                column: stamp_basis_column(),
            }],
        },
    ])
    .with_indices(vec![
        IndexDeclaration::new(
            "idx_search_docs_file",
            "search_docs",
            vec!["file_path".into()],
        ),
        IndexDeclaration::new("idx_search_docs_tier", "search_docs", vec!["tier".into()]),
    ])
}

fn docs_table() -> TableDeclaration {
    TableDeclaration::new(
        "search_docs",
        vec![
            Col::text("node_id"),
            Col::text("file_path"),
            Col::int("length"),
            Col::int("tier"),
        ],
        vec!["node_id".into()],
    )
}

fn meta_table() -> TableDeclaration {
    TableDeclaration::new(
        "search_meta",
        vec![
            Col::int("id"),
            Col::int("documents"),
            Col::int("total_tokens"),
            Col::int("base_generation"),
            Col::int("delta_generation"),
            store_revision_column(),
            stamp_basis_column(),
        ],
        vec!["id".into()],
    )
}

fn store_revision_column() -> Col {
    Col::int("store_revision").nullable()
}

fn stamp_basis_column() -> Col {
    Col::int("stamp_basis").nullable()
}
