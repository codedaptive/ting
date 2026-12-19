use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::layered::FileReads;
use crate::database::query::ascending::ascending;
use crate::database::query::text_column::text_column;
use crate::row::sql_row;

impl Store {
    pub fn file_paths(&self) -> Result<Vec<String>, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return FileReads::file_paths(layer);
        }
        let order = ascending("files", &["path"]);
        self.rows()
            .query_projected("files", &["path"], None, &order, None, None)
            .map_err(StoreError::Kit)?
            .into_iter()
            .map(|row| {
                let row = sql_row(row).map_err(StoreError::Row)?;
                Ok(text_column(&row, "path")?.to_owned())
            })
            .collect()
    }
}
