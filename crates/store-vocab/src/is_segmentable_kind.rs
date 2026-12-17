use crate::delete_uncarried_vocab_names;
use persistence_kit::Column;
use persistence_kit::RowStore;
use persistence_kit::StorageError;
use persistence_kit::StoragePredicate;
use persistence_kit::TypedValue;
use shared_model::NodeKind;
use std::collections::HashSet;
use store_connection::Database;
use store_kit::StoreError;
use store_query::ascending;
use store_query::projected;
use store_query::text_column;
use store_row::sql_row;

/// False for `file` and `import`, true for every other kind (the fork's `isSegmentableKind`, queries.ts:843). A
/// file's basename repeats the symbols inside it, and an import is named after a module specifier, not a symbol, so
/// their rows would only skew the vocabulary. The one gate: the node write (`insert_nodes`) and the overlay write
/// handle's merged name pages (`merged_segmentable_name_pages`) ask it directly, and the plain heal's pages and the
/// plain prune filter nodes by `segmentable_kind_filter`, which is built from it.
pub fn is_segmentable_kind(kind: NodeKind) -> bool {
    !matches!(kind, NodeKind::File | NodeKind::Import)
}

/// `name_segment_vocab_after`: the next page of the segment vocabulary.
pub fn name_segment_vocab_after(
    db: &Database,
    after: Option<(&str, &str)>,
    limit: usize,
) -> Result<Vec<(String, String)>, StoreError> {
    let predicate = after.map(after_key);
    let found = match db.rows().query_projected(
        "name_segment_vocab",
        &["segment", "name"],
        predicate.as_ref(),
        &ascending("name_segment_vocab", &["segment", "name"]),
        Some(limit),
        None,
    ) {
        Ok(found) => found,
        Err(StorageError::BackendError { underlying }) if underlying.contains("no such table") => return Ok(Vec::new()),
        Err(err) => return Err(StoreError::Kit(err)),
    };
    found
        .into_iter()
        .map(|row| {
            let row = sql_row(row).map_err(StoreError::Row)?;
            Ok((text_column(&row, "segment")?.to_string(), text_column(&row, "name")?.to_string()))
        })
        .collect()
}

/// `segment > a OR (segment = a AND name > b)`: the rows whose `(segment, name)` key sorts after `(a, b)`.
fn after_key((segment, name): (&str, &str)) -> StoragePredicate {
    let column = |name: &str| Column::new("name_segment_vocab", name);
    let text = |value: &str| TypedValue::Text(value.to_string());
    StoragePredicate::Or(vec![
        StoragePredicate::Gt(column("segment"), text(segment)),
        StoragePredicate::And(vec![
            StoragePredicate::Eq(column("segment"), text(segment)),
            StoragePredicate::Gt(column("name"), text(name)),
        ]),
    ])
}

/// `prune_name_segment_vocab`: drop the vocabulary rows of names no symbol carries any more.
pub fn prune_name_segment_vocab(db: &Database) -> Result<(), StoreError> {
    db.write_transaction(|rows| {
        let nodes = projected(rows, "nodes", &["name"], &segmentable_kind_filter())?;
        let carried = nodes.iter().map(|row| text_column(row, "name")).collect::<Result<HashSet<_>, _>>()?;
        delete_uncarried_vocab_names(rows, &carried)
    })
}

/// `nodes.kind NOT IN (...)` over the kinds `is_segmentable_kind` refuses (`file`, `import`): the fork's
/// `kind NOT IN ('file', 'import')` in its rebuild page and prune. Built from the gate, so the reads cannot drift
/// from the node write.
fn segmentable_kind_filter() -> StoragePredicate {
    let refused = NodeKind::ALL
        .iter()
        .filter(|kind| !is_segmentable_kind(**kind))
        .map(|kind| TypedValue::Text(kind.as_str().to_string()))
        .collect();
    StoragePredicate::Not(Box::new(StoragePredicate::In(Column::new("nodes", "kind"), refused)))
}

/// The distinct names, in name order, of at most `limit` nodes of a segmentable kind (`segmentable_kind_filter`)
/// whose name sorts after `after` (every name for `None`). The fork pages `SELECT DISTINCT name ... ORDER BY name
/// LIMIT ? OFFSET ?` (queries.ts:1134); the Kit has no `DISTINCT`, so this pages by key instead: node rows ordered
/// by name, which `idx_nodes_name` serves, with equal names next to each other folded into one. A page may hold
/// fewer distinct names than `limit`; calling again after its last name skips that name's remaining rows, so every
/// distinct name comes in exactly one page, and an empty page means there are no more.
pub fn segmentable_names_after(
    rows: &dyn RowStore,
    after: Option<&str>,
    limit: usize,
) -> Result<Vec<String>, StoreError> {
    let mut terms = vec![segmentable_kind_filter()];
    if let Some(after) = after {
        terms.push(StoragePredicate::Gt(Column::new("nodes", "name"), TypedValue::Text(after.to_string())));
    }
    let predicate = StoragePredicate::And(terms);
    let found = rows
        .query_projected("nodes", &["name"], Some(&predicate), &ascending("nodes", &["name"]), Some(limit), None)
        .map_err(StoreError::Kit)?;
    let mut names: Vec<String> = Vec::new();
    for row in found {
        let row = sql_row(row).map_err(StoreError::Row)?;
        let name = text_column(&row, "name")?;
        if names.last().map(String::as_str) != Some(name) {
            names.push(name.to_string());
        }
    }
    Ok(names)
}
