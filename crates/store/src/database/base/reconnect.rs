use std::sync::atomic::Ordering;

use persistence_kit::Storage;

use crate::database::base::connection::Connection;
use crate::database::base::kit_error::kit_error;
use crate::database::base::kit_storage::kit_storage;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::schema::store_schema;

impl Store {
    pub(in crate::database) fn reconnect(&self) -> Result<(), StoreError> {
        let drop_memos = || {
            *self
                .dominant_file_memo
                .lock()
                .unwrap_or_else(|e| e.into_inner()) = None;
            *self
                .name_substring_memo
                .lock()
                .unwrap_or_else(|e| e.into_inner()) = None;
            *self.synth_touch_memo.lock().unwrap_or_else(|e| e.into_inner()) = None;
            *self
                .file_paths_memo
                .lock()
                .unwrap_or_else(|e| e.into_inner()) = None;
            if let Some(layer) = &self.layer {
                layer.shadow_cache.clear();
            }
        };
        drop_memos();
        let storage = kit_storage(&self.path, self.busy_timeout_secs)?;
        let fresh = Connection::open(storage, &self.path);
        let stale = std::mem::replace(&mut *self.lock_connection(), fresh);
        drop(stale);
        self.memo_generation.fetch_add(1, Ordering::SeqCst);
        drop_memos();
        self.lock_connection()
            .storage
            .open(&store_schema())
            .map_err(|err| kit_error(err, &self.path))
    }
}
