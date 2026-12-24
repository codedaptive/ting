use std::path::Path;
use std::sync::atomic::AtomicU64;
use std::sync::Mutex;
use std::time::Duration;

use persistence_kit::Storage;

use super::check_layer_name::check_layer_name;
use crate::location::IdentityName;
use crate::database::base::connection::Connection;
use crate::database::base::kit_error::kit_error;
use crate::database::base::kit_storage::kit_storage;
use crate::database::base::require_layer_kind::require_layer_kind;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::index_state::LayerOrigin;
use crate::database::search_counts::mark_search_counts_pending::mark_search_counts_pending;
use crate::database::wal::storage_wal_bytes::storage_wal_bytes;
use crate::database::wal::wal_heal_thread::WalHealThread;
use crate::database::wal::WAL_HEAL_THRESHOLD_BYTES;
use crate::schema::is_older_store_version;
use crate::schema::store_schema;
use crate::schema::STORE_KIT_ID;
use crate::schema::STORE_SCHEMA_VERSION;

impl Store {
    pub(in crate::database) fn open_layer_writer(
        path: &Path,
        busy_timeout: Duration,
        overlay: bool,
    ) -> Result<Store, StoreError> {
        let busy_timeout_secs = busy_timeout.as_secs_f64();
        let storage = kit_storage(path, busy_timeout_secs)?;
        let version = || {
            storage
                .current_schema_version_for(STORE_KIT_ID)
                .map_err(StoreError::Kit)
        };
        let recorded = version()?;
        let name = (recorded > 0).then(|| IdentityName::of(path)).flatten();
        if is_older_store_version(recorded) && !overlay && name.is_none() {
            drop(storage);
            crate::location::remove_database_files(path).map_err(|error| StoreError::Unreadable {
                path: path.to_path_buf(),
                reason: error.to_string(),
            })?;
            return Self::open_layer_writer(path, busy_timeout, overlay);
        }
        if is_older_store_version(recorded) || recorded > STORE_SCHEMA_VERSION {
            return Err(StoreError::SchemaVersion {
                found: recorded,
                expected: STORE_SCHEMA_VERSION,
            });
        }
        let record = if recorded > 0 {
            check_layer_name(storage.row_store().as_ref(), path, name.as_ref())?
        } else {
            None
        };
        require_layer_kind((recorded > 0).then_some(storage.row_store().as_ref()), path, overlay)?;
        storage
            .open(&store_schema())
            .map_err(|err| kit_error(err, path))?;
        let found = version()?;
        if found != STORE_SCHEMA_VERSION {
            return Err(StoreError::SchemaVersion {
                found,
                expected: STORE_SCHEMA_VERSION,
            });
        }
        let mut store = Store {
            connection: Mutex::new(Connection::open(storage, path)),
            path: path.to_path_buf(),
            writable: true,
            dominant_file_memo: Mutex::new(None),
            name_substring_memo: Mutex::new(None),
            synth_touch_memo: Mutex::new(None),
            file_paths_memo: Mutex::new(None),
            memo_generation: AtomicU64::new(0),
            busy_timeout_secs,
            wal_heal: WalHealThread::idle(),
            layer: None,
            origin: Mutex::new(LayerOrigin::recorded(record.as_ref(), None)),
        };
        if !overlay && recorded == 0 {
            mark_search_counts_pending(store.rows().as_ref())?;
        }
        let wal_bytes = storage_wal_bytes(&store.lock_connection().storage);
        store.wal_heal = WalHealThread::start(path, *WAL_HEAL_THRESHOLD_BYTES, wal_bytes);
        Ok(store)
    }
}
