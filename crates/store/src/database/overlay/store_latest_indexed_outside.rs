use persistence_kit::{Column, OrderClause};

use super::latest_indexed_outside::LatestIndexedOutside;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::query::text_column::text_column;
use crate::row::{sql_row, RowError, SqlValue};

const PAGE: usize = 256;

impl LatestIndexedOutside for Store {
    fn latest_indexed_at_outside(&self, hidden: &dyn Fn(&str) -> bool) -> Result<Option<i64>, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return layer.latest_indexed_at_outside(hidden);
        }
        let order = [OrderClause::descending(Column::new("files", "indexed_at"))];
        let mut offset = 0;
        loop {
            let page = self.rows().query_projected(
                "files",
                &["path", "indexed_at"],
                None,
                &order,
                Some(PAGE),
                Some(offset),
            ).map_err(StoreError::Kit)?;
            let count = page.len();
            for row in page {
                let row = sql_row(row).map_err(StoreError::Row)?;
                if hidden(text_column(&row, "path")?) {
                    continue;
                }
                return match row.get("indexed_at") {
                    Some(SqlValue::Integer(value)) => Ok(Some(*value)),
                    Some(other) => Err(StoreError::Row(RowError::WrongType {
                        column: "indexed_at",
                        expected: "integer",
                        found: other.clone(),
                    })),
                    None => Err(StoreError::Row(RowError::MissingColumn { column: "indexed_at" })),
                };
            }
            if count < PAGE {
                return Ok(None);
            }
            offset += count;
        }
    }
}
