use std::sync::atomic::Ordering;
use std::sync::{Arc, PoisonError};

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
        if self.writable {
            return self.query_file_paths();
        }
        let memo = || {
            self.file_paths_memo
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
        };
        loop {
            let generation = self.memo_generation.load(Ordering::SeqCst);
            let revision = self.content_revision()?;
            if let Some((epoch, stamp, paths)) = memo().clone() {
                if (epoch, stamp) == (generation, revision) {
                    return Ok(paths.to_vec());
                }
            }
            let paths = self.query_file_paths()?;
            if self.content_revision()? != revision {
                continue;
            }
            let stored = Arc::from(paths.clone());
            let mut memo = memo();
            if self.memo_generation.load(Ordering::SeqCst) == generation {
                *memo = Some((generation, revision, stored));
            }
            return Ok(paths);
        }
    }

    fn query_file_paths(&self) -> Result<Vec<String>, StoreError> {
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
