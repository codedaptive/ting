use std::path::Path;
use std::sync::atomic::AtomicU64;
use std::sync::Mutex;

use persistence_kit::{SqliteStorage, Storage};

use super::check_layer_name::check_layer_name;
use crate::location::IdentityName;
use crate::database::base::connection::Connection;
use crate::database::base::require_layer_kind::require_layer_kind;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::index_state::LayerOrigin;
use crate::database::wal::wal_heal_thread::WalHealThread;
use crate::schema::STORE_KIT_ID;
use crate::schema::STORE_SCHEMA_VERSION;

pub(in crate::database) fn reader_store(
    storage: SqliteStorage,
    path: &Path,
    overlay: bool,
    busy_timeout_secs: f64,
) -> Result<Store, StoreError> {
    let found = storage
        .current_schema_version_for(STORE_KIT_ID)
        .map_err(StoreError::Kit)?;
    if found > 0 {
        require_recorded_kind(&storage, path, overlay, found)?;
    }
    if found != STORE_SCHEMA_VERSION {
        return Err(StoreError::SchemaVersion {
            found,
            expected: STORE_SCHEMA_VERSION,
        });
    }
    let record = check_layer_name(
        storage.row_store().as_ref(),
        path,
        IdentityName::of(path).as_ref(),
    )?;
    Ok(Store {
        connection: Mutex::new(Connection::open(storage, path)),
        path: path.to_path_buf(),
        writable: false,
        dominant_file_memo: Mutex::new(None),
        name_substring_memo: Mutex::new(None),
        synth_touch_memo: Mutex::new(None),
        file_paths_memo: Mutex::new(None),
        memo_generation: AtomicU64::new(0),
        busy_timeout_secs,
        wal_heal: WalHealThread::idle(),
        layer: None,
        origin: Mutex::new(LayerOrigin::recorded(record.as_ref(), None)),
    })
}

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
