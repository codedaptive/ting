use std::collections::BTreeSet;

use persistence_kit::{Column, RowStore, StoragePredicate, TypedValue};

use super::OwnLayerKey;
use crate::database::base::same_folder::same_folder;
use crate::database::query::query_mapped::query_mapped;
use crate::database::query::text_eq::text_eq;
use crate::row::read::text;
use crate::StoreError;

pub(super) fn layer_matches(
    rows: &dyn RowStore,
    table: &str,
    key: &OwnLayerKey,
) -> Result<StoragePredicate, StoreError> {
    let index = text_eq(table, "index_folder", &key.index_folder);
    let mut matched: BTreeSet<_> = query_mapped(rows, table, Some(&index), &[], None, |row| {
        text(row, "folder")
    })?
    .into_iter()
    .filter(|folder| same_folder(folder, &key.folder))
    .collect();
    matched.insert(key.folder.clone());
    Ok(StoragePredicate::And(vec![
        index,
        StoragePredicate::In(
            Column::new(table, "folder"),
            matched.into_iter().map(TypedValue::Text).collect(),
        ),
    ]))
}
