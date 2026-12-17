//! `rebuild_search_beside`: rebuild the search sidecar on a scoped thread while other work runs.

use std::cell::Cell;
use std::sync::mpsc;

use index_data::{IndexPhase, IndexProgress};
use index_search::{sink_warning, stamp_batch, store_nodes_with};
use search_sink_api::SearchSink;
use store_handle::Store;

/// Reads every node from `store` on this thread (`store_nodes_with`, one pulse to `progress` per file read), then
/// runs `during` on this thread, handing it `progress`, while a scoped thread rebuilds `search` from those nodes
/// (`rebuild_with_progress`; the sidecar is a separate file). The nodes are read before `during` so the rebuild
/// holds no connection to the database while `during` writes (a resolve pool inside `during` opens its own readers):
/// with a zero busy timeout, a second connection's reads during those writes can make a write fail with "database is
/// locked". When `during` returns, the join waits until
/// the thread ends (its channel of sidecar progress reports closes when the rebuild returns): each wake, for one or
/// more reports since the last, is one pulse to `progress`; the thread is then joined (re-raising its panic). Returns
/// `during`'s value with the sidecar's warning. When the rebuild succeeded, the stamp is taken on `store` after
/// `during` returns (`stamp_batch`), so it is the content revision (`Store::content_revision`) `during`'s writes
/// leave. Nothing after the parse writes node rows, so the nodes read first are the ones a rebuild after `during`
/// would read. When the read fails, `during` still runs and its value
/// comes back with the read's warning, with no rebuild and no stamp.
///
/// A pulse is a report of the phase already shown (`phase`, as the caller last reported it) with current and total 0
/// and no file, and nothing when no phase was reported: cli-index's verbose printer prints nothing for current 0 of
/// total 0 in an unchanged phase and its phase line prints only on a phase change, while a repeat of an N of N report
/// would reprint its 100% line.
pub(crate) fn rebuild_search_beside<T>(
    store: &Store,
    search: &mut (dyn SearchSink + Send),
    progress: &mut dyn FnMut(&IndexProgress),
    phase: &Cell<Option<IndexPhase>>,
    during: impl FnOnce(&mut dyn FnMut(&IndexProgress)) -> T,
) -> (T, Option<String>) {
    let nodes = match store_nodes_with(store, &mut || pulse(progress, phase)) {
        Ok(nodes) => nodes,
        Err(err) => {
            let value = during(&mut *progress);
            return (value, Some(sink_warning("reading the nodes to rebuild from", &err.to_string())));
        }
    };
    let sidecar = &mut *search;
    let (value, rebuilt) = std::thread::scope(|scope| {
        let (read, reads) = mpsc::channel::<()>();
        let rebuild = scope.spawn(move || {
            let mut report = || {
                let _ = read.send(());
            };
            sidecar.rebuild_with_progress(&nodes, &mut report).err().map(|err| sink_warning("rebuild", &err))
        });
        let value = during(&mut *progress);
        while reads.recv().is_ok() {
            reads.try_iter().for_each(drop);
            pulse(progress, phase);
        }
        let rebuilt = rebuild.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic));
        (value, rebuilt)
    });
    (value, rebuilt.or_else(|| stamp_batch(store, search)))
}

/// One pulse: a report of `phase`'s phase with no count, or nothing when no phase was reported yet.
fn pulse(progress: &mut dyn FnMut(&IndexProgress), phase: &Cell<Option<IndexPhase>>) {
    if let Some(phase) = phase.get() {
        progress(&IndexProgress { phase, current: 0, total: 0, current_file: None });
    }
}
