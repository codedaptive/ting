use std::path::Path;
use std::sync::{Arc, OnceLock};

use super::hold_key::HoldKey;
use super::hold_watch_kind::hold_watch_kind;
use super::start_lineage_watch::start_lineage_watch;
use super::WatchKind;
use ::shared::git::default_vcs;
use ::watcher::{watch_turned_off, LineageWatch};
use super::pre_install_buffer::PreInstallBuffer;
use super::pre_install_replay::PreInstallReplay;
use super::service_shared::ServiceShared;
use super::start_hold_watch::start_hold_watch;
use super::stop_watch::stop_watch;
use ::store::Store;
use ::watch_sync::WatchSync;

pub(super) struct EarlyWatch {
    pub(super) lineage: Option<LineageWatch>,
    pub(super) kind: WatchKind,
    pub(super) watch: Option<Arc<WatchSync>>,
    pub(super) records: Arc<OnceLock<Arc<Store>>>,
    pub(super) buffer: Arc<PreInstallBuffer>,
}

impl EarlyWatch {
    pub(super) fn start(shared: &Arc<ServiceShared>, key: &HoldKey, generation: u64) -> EarlyWatch {
        let root = Path::new(&key.root);
        let options = (shared.options.watch_options)();
        let probe = options.watch.probe.clone();
        let (kind, lineage) = hold_watch_kind(shared, root, &probe, &default_vcs());
        let lineage = match lineage {
            Some(chain) if !watch_turned_off(&probe) => {
                start_lineage_watch(shared, key, generation, &chain)
            }
            _ => None,
        };
        let records = Arc::new(OnceLock::new());
        let buffer = Arc::new(PreInstallBuffer::default());
        let watch = start_hold_watch(shared, root, key, generation, &records, &buffer, options).map(Arc::new);
        EarlyWatch { watch, lineage, kind, records, buffer }
    }

    pub(super) fn stop(mut self, shared: &ServiceShared) {
        self.buffer.settle(PreInstallReplay::Lost(OPEN_STOPPED.into()));
        drop(self.lineage.take());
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
