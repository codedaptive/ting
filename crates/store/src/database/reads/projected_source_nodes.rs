use std::collections::HashMap;

use persistence_kit::{RowStore, StoragePredicate};

use ::shared::Language;
use crate::database::base::store_error::StoreError;
use crate::database::query::projected::projected;
use crate::row::{RowError, SqlValue};

pub(super) fn projected_source_nodes(
    rows: &dyn RowStore,
    predicates: Vec<StoragePredicate>,
) -> Result<HashMap<String, (String, Language)>, StoreError> {
    let mut sources = HashMap::new();
    for predicate in predicates {
        for row in projected(rows, "nodes", &["id", "file_path", "language"], &predicate)? {
            let (
                Some(SqlValue::Text(id)),
                Some(SqlValue::Text(file)),
                Some(SqlValue::Text(language)),
            ) = (row.get("id"), row.get("file_path"), row.get("language"))
            else {
                continue;
            };
            let language = language.parse().map_err(|_| {
                StoreError::Row(RowError::UnknownValue {
                    column: "language",
                    value: language.clone(),
                })
            })?;
            sources.insert(id.clone(), (file.clone(), language));
        }
    }
    Ok(sources)
}
