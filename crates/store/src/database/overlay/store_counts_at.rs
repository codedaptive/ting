use std::collections::HashSet;

use ::shared::Language;
use persistence_kit::{Column, OrderClause, StoragePredicate, TypedValue};

use super::counts_at::CountsAt;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::keys::ReferenceKey;
use crate::database::query::text_column::text_column;
use crate::database::query::text_eq::text_eq;
use crate::database::query::text_in_chunks::text_in_chunks;
use crate::database::writes::reference_key_rows::reference_key_rows;
use crate::row::{sql_row, RowError, SqlValue};

const OVERRIDE_CHUNK: usize = 500;
const FILE_PAGE: usize = 256;

impl CountsAt for Store {
    fn file_language_counts_at(&self, paths: &[&str]) -> Result<Vec<(Language, usize)>, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return layer.file_language_counts_at(paths);
        }
        if paths.is_empty() {
            return Ok(Vec::new());
        }
        let rows = self.rows();
        let chunks = text_in_chunks("files", "path", paths);
        let mut counts = Vec::new();
        for (language, _) in self.file_language_counts()? {
            let mut count = 0;
            for chunk in &chunks {
                let predicate = StoragePredicate::And(vec![
                    text_eq("files", "language", language.as_str()),
                    chunk.clone(),
                ]);
                count += rows.count("files", Some(&predicate)).map_err(StoreError::Kit)?;
            }
            if count > 0 {
                counts.push((language, count));
            }
        }
        Ok(counts)
    }

    fn pending_count_hidden(
        &self,
        node_ids: &HashSet<String>,
        overrides: &HashSet<ReferenceKey>,
    ) -> Result<usize, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return layer.pending_count_hidden(node_ids, overrides);
        }
        let rows = self.rows();
        let pending = |term| {
            let predicate = StoragePredicate::And(vec![text_eq("unresolved_refs", "status", "pending"), term]);
            rows.count("unresolved_refs", Some(&predicate)).map_err(StoreError::Kit)
        };
        let mut count = 0;
        let ids: Vec<_> = node_ids.iter().map(String::as_str).collect();
        for chunk in text_in_chunks("unresolved_refs", "from_node_id", &ids) {
            count += pending(chunk)?;
        }
        let other_keys: Vec<_> = overrides.iter().filter(|key| !node_ids.contains(&key.from_node_id)).collect();
        for keys in other_keys.chunks(OVERRIDE_CHUNK) {
            count += pending(StoragePredicate::Or(keys.iter().copied().map(reference_key_rows).collect()))?;
        }
        Ok(count)
    }

    fn latest_indexed_at_excluding(
        &self,
        held_paths: &dyn Fn(&[&str]) -> Result<HashSet<String>, StoreError>,
    ) -> Result<Option<i64>, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return layer.latest_indexed_at_excluding(held_paths);
        }
        let order = [
            OrderClause::descending(Column::new("files", "indexed_at")),
            OrderClause::ascending(Column::new("files", "path")),
        ];
        let rows = self.rows();
        let mut after = None;
        loop {
            let page = rows
                .query_projected("files", &["path", "indexed_at"], after.as_ref(), &order, Some(FILE_PAGE), None)
                .map_err(StoreError::Kit)?
                .into_iter()
                .map(sql_row)
                .collect::<Result<Vec<_>, _>>()
                .map_err(StoreError::Row)?;
            let Some(last) = page.last() else {
                return Ok(None);
            };
            let paths = page.iter().map(|row| text_column(row, "path")).collect::<Result<Vec<_>, _>>()?;
            let excluded = held_paths(&paths)?;
            if let Some(index) = paths.iter().position(|path| !excluded.contains(*path)) {
                return indexed_at(&page[index]).map(Some);
            }
            if page.len() < FILE_PAGE {
                return Ok(None);
            }
            let time = indexed_at(last)?;
            let path = text_column(last, "path")?;
            after = Some(StoragePredicate::Or(vec![
                StoragePredicate::Lt(Column::new("files", "indexed_at"), TypedValue::Int(time)),
                StoragePredicate::And(vec![
                    StoragePredicate::Eq(Column::new("files", "indexed_at"), TypedValue::Int(time)),
                    StoragePredicate::Gt(Column::new("files", "path"), TypedValue::Text(path.to_owned())),
                ]),
            ]));
        }
    }
}

fn indexed_at(row: &std::collections::BTreeMap<String, SqlValue>) -> Result<i64, StoreError> {
    match row.get("indexed_at") {
        Some(SqlValue::Integer(time)) => Ok(*time),
        Some(other) => Err(StoreError::Row(RowError::WrongType {
            column: "indexed_at",
            expected: "integer",
            found: other.clone(),
        })),
        None => Err(StoreError::Row(RowError::MissingColumn { column: "indexed_at" })),
    }
}
