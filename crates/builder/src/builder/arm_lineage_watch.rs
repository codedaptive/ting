use std::path::PathBuf;
use std::sync::Arc;

use super::hold_key::HoldKey;
use super::note_lineage_event::note_lineage_event;
use super::rearm_lineage_watch::rearm_lineage_watch;
use super::service_shared::ServiceShared;
use super::start_lineage_watch::check_lineage_freshness;
use ::shared::git::default_vcs;
use ::watcher::LineageWatch;

pub(super) fn arm_lineage_watch(
    shared: &Arc<ServiceShared>,
    key: &HoldKey,
    generation: u64,
    arm: u64,
    paths: Vec<PathBuf>,
) -> Option<LineageWatch> {
    let root = &key.root;
    let weak = Arc::downgrade(shared);
    let held = key.clone();
    let started = paths.clone();
    let on_change = move || {
        let Some(shared) = weak.upgrade() else { return };
        if let Some(event) = note_lineage_event(&shared, &held, generation, arm, &started, &default_vcs()) {
            rearm_lineage_watch(&shared, &held, generation, arm, event);
            check_lineage_freshness(&shared, &held);
        }
    };
    match LineageWatch::start(&paths, on_change) {
        Ok(watch) => {
            shared.log(&format!("Lineage watch active for {root}"));
            Some(watch)
        }
        Err(error) => {
            shared.log(&format!("could not start lineage watch for {root}: {error:?}"));
            None
        }
    }
}
