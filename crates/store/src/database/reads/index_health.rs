use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::layered::FileReads;
use crate::database::query::missing_symbols_candidates::missing_symbols_candidates;
use crate::database::reads::health_from_files::health_from_files;
use crate::row::{health_file_from_row, KitRow};

impl Store {
    pub fn index_health(&self) -> Result<::shared::IndexHealth, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return FileReads::index_health(layer);
        }
        let rows = self.rows().query_projected(
            "files",
            &["path", "language", "node_count", "errors"],
            Some(&missing_symbols_candidates()),
            &[],
            None,
            None,
        ).map_err(StoreError::Kit)?;
        health_from_files(rows.into_iter().map(|row| {
            let row = KitRow::from_kit(row).map_err(StoreError::Row)?;
            health_file_from_row(&row).map_err(StoreError::Row)
        }))
    }
}
