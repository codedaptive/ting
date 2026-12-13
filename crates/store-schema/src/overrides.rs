use persistence_kit::ColumnDeclaration as Col;
use persistence_kit::TableDeclaration;
use persistence_kit::TypedValue;
use store_row::ABSENT_COORDINATE;

/// One row per base edge hidden in this layer. The primary key `(source, target, kind, line, col)` is the `edges`
/// table's unique key, with `line` and `col` NOT NULL and `ABSENT_COORDINATE` for no coordinate as
/// there. There is no rowid `id` column: a rowid belongs to one file, and a key across layers is never a rowid.
pub(super) fn edge_overrides_table() -> TableDeclaration {
    let coordinate = |name: &str| Col::int(name).with_default(TypedValue::Int(ABSENT_COORDINATE));
    TableDeclaration::new(
        "edge_overrides",
        vec![Col::text("source"), Col::text("target"), Col::text("kind"), coordinate("line"), coordinate("col")],
        vec!["source".into(), "target".into(), "kind".into(), "line".into(), "col".into()],
    )
}

/// One row per path deleted in this layer: it hides the base's rows for that path. `path` is the primary key, so a
/// path is tombstoned at most once.
pub(super) fn path_tombstones_table() -> TableDeclaration {
    TableDeclaration::new("path_tombstones", vec![Col::text("path")], vec!["path".into()])
}

/// One row per base reference hidden in this layer; the overriding row lives in the overlay's `unresolved_refs`.
/// The primary key `(from_node_id, reference_name, reference_kind, line, col)` is the overlay's reference key.
/// `unresolved_refs` has no unique constraint, so base rows identical on this key are hidden and
/// overridden together, by one override row.
pub(super) fn reference_overrides_table() -> TableDeclaration {
    TableDeclaration::new(
        "reference_overrides",
        vec![
            Col::text("from_node_id"),
            Col::text("reference_name"),
            Col::text("reference_kind"),
            Col::int("line"),
            Col::int("col"),
        ],
        vec!["from_node_id".into(), "reference_name".into(), "reference_kind".into(), "line".into(), "col".into()],
    )
}

/// Every table an overlay holds rows of, in the order a full clear deletes them: `synthesis_inputs` goes before
/// `files`, whose delete would cascade to it. `LayeredStore::clear_overlay_removing` empties them
/// for a rebuild, and `reference_copy_ordinal_migration` empties them on an overlay that holds a reference override.
pub const OVERLAY_TABLES: [&str; 11] = [
    "synthesis_inputs",
    "path_tombstones",
    "edge_overrides",
    "reference_overrides",
    "name_segment_vocab",
    "unresolved_refs",
    "edges",
    "search_terms",
    "search_lengths",
    "nodes",
    "files",
];
