use std::path::Path;

use persistence_kit::TypedValue::{Int, Text};
use persistence_kit::{Storage, StoragePredicate};

use crate::location::IdentityName;

use crate::database::base::in_transaction::in_transaction;
use crate::database::base::kit_storage::kit_storage;
use crate::database::base::open_writer::WRITER_BUSY_TIMEOUT_SECS;
use crate::StoreError;

pub(super) fn clear_copied_identity(dest: &Path) -> Result<(), StoreError> {
    let storage = kit_storage(dest, WRITER_BUSY_TIMEOUT_SECS)?;
    in_transaction(
        &storage,
        || {
            let rows = storage.row_store();
            let copied = match IdentityName::of(dest) {
                Some(IdentityName::Own(own)) => {
                    let records = rows
                        .query("own_generation", None, &[], None, None)
                        .map_err(StoreError::Kit)?;
                    records.into_iter().next().map(|mut row| {
                        row.values.insert("folder".into(), Text(own.folder));
                        row.values.insert("index_folder".into(), Text(own.index_folder));
                        row.values.insert(
                            "generation".into(),
                            Int(i64::from_ne_bytes(own.generation.to_ne_bytes())),
                        );
                        row.values
                    })
                }
                _ => None,
            };
            for table in ["graph_identity", "own_generation"] {
                rows.delete(table, &StoragePredicate::IsTrue).map_err(StoreError::Kit)?;
            }
            if let Some(values) = copied {
                rows.insert("own_generation", values).map_err(StoreError::Kit)?;
            }
            Ok(())
        },
        || {},
    )?;
    storage.close().map_err(StoreError::Kit)
}
