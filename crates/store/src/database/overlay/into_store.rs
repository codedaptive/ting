use std::sync::atomic::AtomicU64;
use std::sync::Mutex;

use super::layered_store::LayeredStore;
use crate::database::base::store::Store;
use crate::database::wal::wal_heal_thread::WalHealThread;

impl LayeredStore {
    pub fn into_store(self) -> Store {
        let overlay = &self.overlay;
        let connection = overlay.lock_connection().share();
        Store {
            connection: Mutex::new(connection),
            path: overlay.path.clone(),
            writable: overlay.writable,
            dominant_file_memo: Mutex::new(None),
            name_substring_memo: Mutex::new(None),
            synth_touch_memo: Mutex::new(None),
            file_paths_memo: Mutex::new(None),
            memo_generation: AtomicU64::new(0),
            busy_timeout_secs: overlay.busy_timeout_secs,
            wal_heal: WalHealThread::idle(),
            layer: Some(Box::new(self)),
            origin: Mutex::new(None),
        }
    }
}
