use persistence_kit::{Column, StoragePredicate, TypedValue};
use shared_model::{Language, Node, NodeKind};
use store_connection::Database;
use store_kit::StoreError;
use store_query::{ascending, query_mapped};
use store_row::node_from_row;

/// Return top-level nodes whose signatures mention at least one name.
/// The order is by kind, file path, start line and id.
pub fn top_level_signature_nodes(
    db: &Database,
    kinds: &[NodeKind],
    languages: &[Language],
    names: &[&str],
) -> Result<Vec<Node>, StoreError> {
    if kinds.is_empty() || languages.is_empty() || names.is_empty() {
        return Ok(Vec::new());
    }
    let predicate = StoragePredicate::And(vec![
        text_in("kind", kinds.iter().map(|k| k.as_str())),
        text_in("language", languages.iter().map(|l| l.as_str())),
    ]);
    let order = ascending("nodes", &["kind", "file_path", "start_line", "id"]);
    let nodes = query_mapped(db.rows().as_ref(), "nodes", Some(&predicate), &order, None, node_from_row)?;
    // The Kit has no column = column term and no case-sensitive contains (LIKE ignores case and reads `_` as a
    // wildcard), so the top-level and name tests run here, as SQLite's `instr` would.
    Ok(nodes
        .into_iter()
        .filter(|node| node.qualified_name == node.name)
        .filter(|node| node.signature.as_deref().is_some_and(|s| names.iter().any(|name| s.contains(name))))
        .collect())
}

/// `nodes.column IN (values)`.
fn text_in<'a>(column: &str, values: impl Iterator<Item = &'a str>) -> StoragePredicate {
    let values = values.map(|v| TypedValue::Text(v.to_string())).collect();
    StoragePredicate::In(Column::new("nodes", column), values)
}
