//! Read only the paths in the partial index of files that declare a test level.

use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::layered::FileReads;
use crate::database::query::projected::projected;
use crate::database::query::text_column::text_column;
use persistence_kit::{Column, StoragePredicate};
use std::collections::HashSet;

impl Store {
    pub fn declared_test_paths(&self) -> Result<HashSet<String>, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return layer.declared_test_paths();
        }
        let declared = StoragePredicate::IsNotNull(Column::new("files", "test_level"));
        projected(self.rows().as_ref(), "files", &["path"], &declared)?
            .iter()
            .map(|row| Ok(text_column(row, "path")?.to_owned()))
            .collect()
    }

    /// Keep this index's declarations visible to path predicates for the duration of the read.
    pub fn test_scope(&self) -> Result<::shared::DeclaredTests, StoreError> {
        self.declared_test_paths().map(::shared::DeclaredTests::enter)
    }
}
