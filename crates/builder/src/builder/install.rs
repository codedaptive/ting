use std::path::Path;
use std::sync::Arc;

use super::early_watch::EarlyWatch;
use super::hold_key::HoldKey;
use super::hold_phase::HoldPhase;
use super::pre_install_replay::PreInstallReplay;
use super::service_shared::ServiceShared;
use super::settle_owed::settle_owed;
use super::start_lineage_watch::check_lineage_freshness;
use super::stop_watch::stop_watch;
use crate::folder::mark_writer_ready_in;
use crate::JobKind;

pub(super) fn install(
    shared: &Arc<ServiceShared>,
    key: &HoldKey,
    generation: u64,
    store: Arc<::store::Store>,
    catch_up_owed: bool,
    mut early: EarlyWatch,
) {
    let root = &key.root;
    let folder = key.folder.as_deref();
    let _ = early.records.set(store.clone());
    let mut watch = early.watch.take();
    let mut state = shared.lock();
    let stopping = state.stopping;
    let open = state.hold_mut(key, generation).is_some_and(|hold| !hold.closed) && !stopping;
    if open {
        settle_owed(&mut state, key);
    }
    let catch_up = open && catch_up_owed;
    let queued = if catch_up { state.queue.enqueue(JobKind::CatchUp, &key.root, folder, &[]).map(Some) } else { Ok(None) };
    if open && queued.is_ok() {
        state.failed_builds.remove(key);
    }
    let mut has_lineage = false;
    if let Some(hold) = state.hold_mut(key, generation) {
        hold.owner = true;
        hold.store = Some(store);
        hold.watch = if stopping { None } else { watch.take() };
        hold.watch_kind = Some(early.kind);
        hold.lineage = if stopping { None } else { early.lineage.take() };
        has_lineage = hold.lineage.is_some();
        hold.phase = HoldPhase::Held;
        hold.caught_up = !catch_up;
        hold.catch_up_owed = catch_up && queued.is_err();
    }
    let seen = early.buffer.drain();
    let replayed = match seen {
        Some(paths) if open && !catch_up => state.queue.enqueue(JobKind::WatchSync, root, folder, &paths).map(Some),
        _ => Ok(None),
    };
    early.buffer.settle(match (open, &queued, &replayed) {
        (false, _, _) => PreInstallReplay::Lost(format!("{root} was released by the index builder")),
        (true, Ok(Some(id)), _) | (true, _, Ok(Some(id))) => PreInstallReplay::Job(id.clone()),
        (true, Err(e), _) | (true, _, Err(e)) => PreInstallReplay::Lost(e.to_string()),
        (true, Ok(None), Ok(None)) => PreInstallReplay::Nothing,
    });
    drop(state);
    if open && !catch_up {
        if has_lineage {
            check_lineage_freshness(shared, key);
        }
        if let Err(e) = mark_writer_ready_in(Path::new(root), folder) {
            shared.log(&format!("could not mark the writer of {root} ready: {e}"));
        }
    }
    shared.notify();
    if let Some(unused) = watch {
        stop_watch(shared, unused);
    }
    if let Err(e) = queued {
        shared.log(&format!("could not queue the catch-up of {root}: {e}"));
    }
    if let Err(e) = replayed {
        shared.log(&format!("could not queue the changes seen while {root} opened: {e}"));
    }
}
