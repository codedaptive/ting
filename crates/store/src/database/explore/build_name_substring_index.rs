//! `build_name_substring_index`: load the supported names once, deduplicated with ASCII folding.

use super::name_substring_index::NameSubstringIndex;
use super::name_substring_kinds::NAME_SUBSTRING_KINDS;
use crate::Store;
use crate::StoreError;
use persistence_kit::{Column, OrderClause, StoragePredicate, TypedValue};
use std::collections::HashMap;
use std::sync::Mutex;

/// None means a name or key cannot be indexed exactly; SQL remains the authority for that revision.
/// A malformed candidate outside a query's hits must not introduce a new decoding error for that query.
pub(super) fn build_name_substring_index(
    store: &Store,
) -> Result<Option<NameSubstringIndex>, StoreError> {
    let predicate = StoragePredicate::In(
        Column::new("nodes", "kind"),
        NAME_SUBSTRING_KINDS
            .iter()
            .map(|k| TypedValue::Text((*k).into()))
            .collect(),
    );
    let order: Vec<_> = ["kind", "file_path", "start_line", "id"]
        .iter()
        .map(|c| OrderClause::ascending(Column::new("nodes", *c)))
        .collect();
    let rows = store
        .rows()
        .query_projected(
            "nodes",
            &["row_id", "id", "kind", "name"],
            Some(&predicate),
            &order,
            None,
            None,
        )
        .map_err(StoreError::Kit)?;
    let mut index = NameSubstringIndex {
        hay: String::new(),
        starts: Vec::new(),
        groups: Vec::new(),
        entries: Vec::new(),
        orders: Mutex::new(HashMap::new()),
    };
    let mut names = HashMap::new();
    for row in rows {
        let (
            Some(TypedValue::Text(id)),
            Some(TypedValue::Text(kind)),
            Some(TypedValue::Text(name)),
            Some(TypedValue::Int(row_id)),
        ) = (
            row.values.get("id"),
            row.values.get("kind"),
            row.values.get("name"),
            row.values.get("row_id"),
        )
        else {
            return Ok(None);
        };
        if name.contains('\0') {
            return Ok(None);
        }
        let folded = name.to_ascii_lowercase();
        let next = names.len();
        let group = *names.entry(folded.clone()).or_insert_with(|| {
            index.starts.push(index.hay.len());
            index.hay.push_str(&folded);
            index.hay.push('\0');
            index.groups.push(Vec::new());
            next
        });
        index.groups[group].push(index.entries.len());
        index
            .entries
            .push((id.clone(), kind.clone(), name.chars().count(), *row_id));
    }
    index.starts.push(index.hay.len());
    Ok(Some(index))
}
