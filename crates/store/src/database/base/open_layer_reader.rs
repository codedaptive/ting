use std::path::Path;
use std::sync::atomic::AtomicU64;
use std::sync::{Arc, Mutex};

use persistence_kit::{SqliteStorage, Storage};

use crate::database::base::connection::Connection;
use crate::database::base::kit_admission::kit_admission;
use crate::database::base::reader_busy_timeout_secs::READER_BUSY_TIMEOUT_SECS;
use crate::database::base::require_layer_kind::require_layer_kind;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::wal::wal_heal_thread::WalHealThread;
use crate::schema::STORE_KIT_ID;
use crate::schema::STORE_SCHEMA_VERSION;

impl Store {
    pub(in crate::database) fn open_layer_reader(path: &Path, overlay: bool) -> Result<Store, StoreError> {
        if !path.is_file() {
            return Err(StoreError::NoIndex {
                path: path.to_path_buf(),
            });
        }
        let refused = |found| StoreError::SchemaVersion {
            found,
            expected: STORE_SCHEMA_VERSION,
        };
        let admitted = kit_admission(path, READER_BUSY_TIMEOUT_SECS).map_err(|error| match error {
            error if error.is_not_a_database() => refused(0),
            error if error.is_busy() => error,
            StoreError::Kit(error) => StoreError::Unreadable {
                path: path.to_path_buf(),
                reason: error.to_string(),
            },
            error => error,
        })?;
        let Some(storage) = admitted else {
            return Err(StoreError::NoIndex {
                path: path.to_path_buf(),
            });
        };
        let found = storage
            .current_schema_version_for(STORE_KIT_ID)
            .map_err(StoreError::Kit)?;
        if found > 0 {
            require_recorded_kind(&storage, path, overlay, found)?;
        }
        if found != STORE_SCHEMA_VERSION {
            return Err(refused(found));
        }
        Ok(Store {
            connection: Mutex::new(Connection {
                rows: storage.row_store(),
                storage: Arc::new(storage),
            }),
            path: path.to_path_buf(),
            writable: false,
            dominant_file_memo: Mutex::new(None),
            name_substring_memo: Mutex::new(None),
            memo_generation: AtomicU64::new(0),
            busy_timeout_secs: READER_BUSY_TIMEOUT_SECS,
            wal_heal: WalHealThread::idle(),
            layer: None,
        })
    }
}

/// `require_layer_kind` on a file recording version `found`. A failed, non-busy kind read at another version is
/// ignored: such a file may have no `project_metadata` table, and the version check refuses it.
fn require_recorded_kind(
    storage: &SqliteStorage,
    path: &Path,
    overlay: bool,
    found: i32,
) -> Result<(), StoreError> {
    match require_layer_kind(Some(storage.row_store().as_ref()), path, overlay) {
        Err(error @ StoreError::Kit(_)) if found != STORE_SCHEMA_VERSION && !error.is_busy() => {
            Ok(())
        }
        kind => kind,
    }
}
