use persistence_kit::{Column, IndexDeclaration, StoragePredicate, TypedValue};

pub(super) fn store_indices() -> Vec<IndexDeclaration> {
    let index = |name: &str, table: &str, columns: &[&str]| {
        IndexDeclaration::new(name, table, columns.iter().map(|c| c.to_string()).collect())
    };
    let bound = || StoragePredicate::IsNotNull(Column::new("edges", "ref_name"));
    vec![
        index("idx_nodes_row_id", "nodes", &["row_id"]).unique(),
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
        index("idx_edges_ref_name", "edges", &["ref_name"]).with_predicate(bound()),
        index("idx_edges_ref_name_tail", "edges", &["ref_name_tail"]).with_predicate(bound()),
        index("idx_edges_ref_member_tail", "edges", &["ref_member_tail"]).with_predicate(bound()),
        index("idx_files_language", "files", &["language"]),
        index("idx_files_indexed_at", "files", &["indexed_at"]),
        index("idx_files_node_count", "files", &["node_count"]),
        index("idx_files_errors", "files", &["node_count"])
            .with_predicate(StoragePredicate::IsNotNull(Column::new("files", "errors"))),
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
        index("idx_layer_node_pairs_base", "layer_node_pairs", &["base_node_id"]),
        index("idx_edge_override_causes_cause", "edge_override_causes", &["cause"]),
        index(
            "idx_reference_override_causes_cause",
            "reference_override_causes",
            &["cause"],
        ),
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
