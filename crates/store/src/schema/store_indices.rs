//! `store_indices`: the indexes on the store's tables.

use persistence_kit::{Column, IndexDeclaration, StoragePredicate, TypedValue};

/// The indexes every query class of the store seeks on (design note, section 3). The fork's expression indexes
/// become plain indexes over the store-written columns `name_lower` and `member_tail`, and its `GLOB 'module:*'`
/// over `module_parked`, since a Kit predicate cannot spell an expression. The `edges` indexes are
/// `idx_edges_target_kind` and `idx_edges_kind`; lookups by `source` seek the index of the unique constraint that
/// leads with `source` (`edges_table`), and the reads' explicit `ORDER BY` sorts each node's edges. The fork's
/// partial indexes on `unresolved_refs` stay partial, so each one holds only the rows its reads ask for:
/// - `idx_unresolved_pending_id` holds pending rows only: the pending keyset (`pending_references_after`) and the
///   pending counts read it, a failed read's `status = 'failed'` term cannot pick it, and parking a row removes one
///   entry from it.
/// - `idx_unresolved_failed_tail` holds failed rows only, keyed by the `name_tail` they are parked under.
/// - `idx_unresolved_failed_module_name` and `idx_unresolved_failed_module_member` hold failed rows parked on a
///   module. Both lead with `status`, as the fork's do: the equality term on the leading column keeps the planner
///   on the small index rather than a full index over `reference_name`.
///
/// Each predicate is the value the reads build (`text_eq` for `status`, `Eq` on `module_parked` with `Int(1)`), so
/// SQLite matches it against the queries' bound terms.
pub(super) fn store_indices() -> Vec<IndexDeclaration> {
    let index = |name: &str, table: &str, columns: &[&str]| {
        IndexDeclaration::new(name, table, columns.iter().map(|c| c.to_string()).collect())
    };
    vec![
        index(
            "idx_nodes_name",
            "nodes",
            &["name", "file_path", "start_line", "id"],
        ),
        index("idx_nodes_qualified_name", "nodes", &["qualified_name"]),
        index("idx_nodes_name_lower", "nodes", &["name_lower"]),
        index("idx_nodes_file", "nodes", &["file_path", "start_line"]),
        index(
            "idx_nodes_kind",
            "nodes",
            &["kind", "file_path", "start_line", "id"],
        ),
        index("idx_nodes_language", "nodes", &["language"]),
        index("idx_edges_target_kind", "edges", &["target", "kind"]),
        index("idx_edges_kind", "edges", &["kind"]),
        index("idx_files_language", "files", &["language"]),
        index("idx_files_indexed_at", "files", &["indexed_at"]),
        index("idx_files_declared_tests", "files", &["path"])
            .with_predicate(StoragePredicate::IsNotNull(Column::new("files", "test_level"))),
        index("idx_files_generated", "files", &["generated", "path"]),
        index(
            "idx_unresolved_from_name",
            "unresolved_refs",
            &["from_node_id", "reference_name"],
        ),
        index(
            "idx_unresolved_name",
            "unresolved_refs",
            &["reference_name"],
        ),
        index(
            "idx_unresolved_file_path",
            "unresolved_refs",
            &["file_path"],
        ),
        index("idx_unresolved_pending_id", "unresolved_refs", &["id"])
            .with_predicate(status("pending")),
        index("idx_unresolved_failed_tail", "unresolved_refs", &["name_tail"])
            .with_predicate(status("failed")),
        index(
            "idx_unresolved_failed_module_name",
            "unresolved_refs",
            &["status", "reference_name"],
        )
        .with_predicate(module_parked()),
        index(
            "idx_unresolved_failed_module_member",
            "unresolved_refs",
            &["status", "member_tail"],
        )
        .with_predicate(module_parked()),
        index("idx_search_lengths_file", "search_lengths", &["file_path"]),
        index("idx_search_terms_term", "search_terms", &["term", "file_path"]),
    ]
}

/// `unresolved_refs.status = value`, the term `text_eq` builds for the reads.
fn status(value: &str) -> StoragePredicate {
    StoragePredicate::Eq(
        Column::new("unresolved_refs", "status"),
        TypedValue::Text(value.to_string()),
    )
}

/// A failed row parked on a module: `status = 'failed' AND module_parked = 1`.
fn module_parked() -> StoragePredicate {
    StoragePredicate::And(vec![
        status("failed"),
        StoragePredicate::Eq(
            Column::new("unresolved_refs", "module_parked"),
            TypedValue::Int(1),
        ),
    ])
}
