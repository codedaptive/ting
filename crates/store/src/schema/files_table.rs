//! `files_table`: the `files` table.

use persistence_kit::{ColumnDeclaration as Col, TableDeclaration, TypedValue};

/// One row per indexed file, keyed by its project-relative path. `errors` is JSON text; `generated` is 0 or 1.
pub(super) fn files_table() -> TableDeclaration {
    TableDeclaration::new(
        "files",
        vec![
            Col::text("path"),
            Col::text("content_hash"),
            Col::text("language"),
            Col::int("size"),
            Col::int("modified_at"),
            Col::int("indexed_at"),
            Col::int("node_count").with_default(TypedValue::Int(0)),
            Col::text("errors").nullable(),
            Col::int("generated").with_default(TypedValue::Int(0)),
            Col::text("test_level").nullable(),
        ],
        vec!["path".into()],
    )
}
