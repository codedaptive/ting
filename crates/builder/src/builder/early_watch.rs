use std::path::Path;
use std::sync::{Arc, RwLock, Weak};

use super::hold_key::HoldKey;
use super::pre_install_buffer::PreInstallBuffer;
use super::pre_install_replay::PreInstallReplay;
use super::service_shared::ServiceShared;
use super::start_hold_watch::start_hold_watch;
use super::stop_watch::stop_watch;
use ::store::Store;
use ::watch_sync::WatchSync;

pub(super) struct EarlyWatch {
    pub(super) watch: Option<Arc<WatchSync>>,
    pub(super) records: Arc<RwLock<Weak<Store>>>,
    pub(super) buffer: Arc<PreInstallBuffer>,
}

impl EarlyWatch {
    pub(super) fn start(shared: &Arc<ServiceShared>, key: &HoldKey, generation: u64) -> EarlyWatch {
        let records = Arc::new(RwLock::new(Weak::new()));
        let buffer = Arc::new(PreInstallBuffer::default());
        let watch = start_hold_watch(shared, Path::new(&key.root), key, generation, &records, &buffer).map(Arc::new);
        EarlyWatch { watch, records, buffer }
    }

    pub(super) fn stop(mut self, shared: &ServiceShared) {
        self.buffer.settle(PreInstallReplay::Lost(OPEN_STOPPED.into()));
        if let Some(watch) = self.watch.take() {
            stop_watch(shared, watch);
        }
    }
}

const OPEN_STOPPED: &str = "the open stopped before the index was installed";

impl Drop for EarlyWatch {
    fn drop(&mut self) {
        self.buffer.settle(PreInstallReplay::Lost(OPEN_STOPPED.into()));
    }
}
