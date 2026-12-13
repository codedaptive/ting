use builder_holds::{HoldKey, ServiceShared};
use index::project_index::open_hold_search;
use search::search::corpus::SearchWriter;
use store::Store;

/// The search writer of a sync job on the hold of `key` and `generation`, taken before the job writes, so a sidecar
/// opened here is checked against the content revision `store` has now: the hold's own writer when it keeps one (taken
/// off the hold; `put_back_search` returns it), else one opened and checked with `open_hold_search`, which rebuilds a
/// missing sidecar or one whose stamp is not that content revision. A hold that is closed or of another generation is
/// left as it is and the job gets an opened writer, which `put_back_search` then drops. A warning from the open or the
/// check is logged under `key`'s root and the writer dropped (the job runs with none), so the job never runs with a
/// sidecar its check did not pass. Dropping it is right: `open_hold_search` (index
/// `project_index/open_hold_search.rs:15-26`) runs `check_search` on every open, so the sidecar left behind is checked
/// again at the next open and never used stale.
pub(crate) fn take_hold_search(
    shared: &ServiceShared,
    key: &HoldKey,
    generation: u64,
    store: &Store,
) -> Option<SearchWriter> {
    let held = shared.lock().hold_mut(key, generation).filter(|hold| !hold.closed).and_then(|hold| hold.search.take());
    if held.is_some() {
        return held;
    }
    match open_hold_search(store, store.path()) {
        (writer, None) => writer,
        (_, Some(warning)) => {
            shared.log(&format!("{}: {warning}", key.root));
            None
        }
    }
}

/// Returns `writer` to the hold of `key` and `generation` it was taken or opened for (`take_hold_search`), unless that hold was
/// released (or replaced) meanwhile: then the writer is dropped here, closing it, once the service's lock is let go.
pub(crate) fn put_back_search(shared: &ServiceShared, key: &HoldKey, generation: u64, writer: Option<SearchWriter>) {
    let mut state = shared.lock();
    let unused = match state.hold_mut(key, generation).filter(|hold| !hold.closed) {
        Some(hold) => {
            hold.search = writer;
            None
        }
        None => writer,
    };
    drop(state);
    drop(unused);
}
