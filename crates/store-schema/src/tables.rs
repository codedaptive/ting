use persistence_kit::ColumnDeclaration as Col;
use persistence_kit::TableDeclaration;
use persistence_kit::TypedValue;
use store_row::ABSENT_COORDINATE;

/// One row per relationship. `id` is a nullable INTEGER primary key, which SQLite makes the rowid and fills in
/// when an insert leaves it out (PersistenceKit cannot declare AUTOINCREMENT). `line` and `col` are NOT NULL with
/// `ABSENT_COORDINATE` for no coordinate, so the unique constraint on `(source, target, kind, line, col)` is the
/// fork's `idx_edges_identity`: an edge emitted twice is stored once. That constraint's index also serves lookups
/// by `source`.
pub(super) fn edges_table() -> TableDeclaration {
    let coordinate = |name: &str| Col::int(name).with_default(TypedValue::Int(ABSENT_COORDINATE));
    TableDeclaration::new(
        "edges",
        vec![
            Col::int("id").nullable(),
            Col::text("source"),
            Col::text("target"),
            Col::text("kind"),
            Col::text("metadata").nullable(),
            coordinate("line"),
            coordinate("col"),
            Col::text("provenance").nullable(),
        ],
        vec!["id".into()],
    )
    .with_unique_constraints(vec![vec![
        "source".into(),
        "target".into(),
        "kind".into(),
        "line".into(),
        "col".into(),
    ]])
}

/// One row per symbol. `name_lower` is `name` with ASCII letters lowered, written by the store: PersistenceKit has
/// no expression index for the fork's `lower(name)`, and the fork's `lower()` folds ASCII only. Flags
/// are 0 or 1; `decorators` and `type_parameters` are JSON text. `row_id` equals the row's SQLite rowid
/// (`insert_nodes` writes it, `node_row_id_migration` fills it on an older file): the node catalog projects and pages
/// by it because the EE Kit refuses to project a column the declaration does not name, and `rowid` is not
/// declared.
/// It is nullable so the migration can add it to a file that already has rows.
pub(super) fn nodes_table() -> TableDeclaration {
    let flag = |name: &str| Col::int(name).with_default(TypedValue::Int(0));
    TableDeclaration::new(
        "nodes",
        vec![
            Col::text("id"),
            Col::text("kind"),
            Col::text("name"),
            Col::text("name_lower"),
            Col::text("qualified_name"),
            Col::text("file_path"),
            Col::text("language"),
            Col::int("start_line"),
            Col::int("end_line"),
            Col::int("start_column"),
            Col::int("end_column"),
            Col::text("docstring").nullable(),
            Col::text("signature").nullable(),
            Col::text("visibility").nullable(),
            flag("is_exported"),
            flag("is_async"),
            flag("is_static"),
            flag("is_abstract"),
            Col::text("decorators").nullable(),
            Col::text("type_parameters").nullable(),
            Col::text("return_type").nullable(),
            Col::int("updated_at"),
            Col::int("row_id").nullable(),
        ],
        vec!["id".into()],
    )
}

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
        ],
        vec!["path".into()],
    )
}

/// Key-value facts about the index (the fork's `project_metadata`), with the time each was last set.
pub(super) fn project_metadata_table() -> TableDeclaration {
    TableDeclaration::new(
        "project_metadata",
        vec![Col::text("key"), Col::text("value"), Col::int("updated_at")],
        vec!["key".into()],
    )
}

/// One row per reference extraction could not bind. `id` is the rowid (as in `edges_table`) and is
/// `UnresolvedReference::row_id`. `status` is `pending` until a resolution pass parks the row as `failed` under
/// `name_tail`. Two columns stand in for expressions in the fork's indexes, which a Kit index predicate cannot spell:
/// `member_tail` (what follows the last dot of `reference_name`, the fork's `MEMBER_TAIL_SQL`) and `module_parked`
/// (1 when `name_tail` starts with `module:`, the fork's `GLOB 'module:*'`). The partial indexes over these rows are
/// declared in `store_indices`. `copy_ordinal` is set only on an overlay's copy of a base row (`copy_base_references`):
/// the base row's index among the base's rows of its reference key, in `references_from` order, so the copy answers
/// in that row's place (`in_place_pairs`). It is an ordinal, never a base row id, and it goes with its row.
pub(super) fn unresolved_refs_table() -> TableDeclaration {
    let text_default = |name: &str, value: &str| Col::text(name).with_default(TypedValue::Text(value.into()));
    TableDeclaration::new(
        "unresolved_refs",
        vec![
            Col::int("id").nullable(),
            Col::text("from_node_id"),
            Col::text("reference_name"),
            Col::text("reference_kind"),
            Col::int("line"),
            Col::int("col"),
            Col::text("candidates").nullable(),
            text_default("file_path", ""),
            text_default("language", "unknown"),
            text_default("status", "pending"),
            text_default("name_tail", ""),
            Col::text("member_tail"),
            Col::int("module_parked").with_default(TypedValue::Int(0)),
            Col::int("copy_ordinal").nullable(),
        ],
        vec!["id".into()],
    )
}
