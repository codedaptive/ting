use std::cell::Cell;
use std::sync::mpsc;

use super::{IndexPhase, IndexProgress};
use crate::{sink_warning, stamp_batch};
use ::search::SearchSink;
use ::shared::Node;
use ::store::Store;

pub(crate) fn rebuild_search_beside_nodes<T>(
    store: &Store,
    search: &mut (dyn SearchSink + Send),
    nodes: Vec<Node>,
    progress: &mut dyn FnMut(&IndexProgress),
    phase: &Cell<Option<IndexPhase>>,
    during: impl FnOnce(&mut dyn FnMut(&IndexProgress)) -> T,
) -> (T, Option<String>) {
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

pub(super) fn pulse(progress: &mut dyn FnMut(&IndexProgress), phase: &Cell<Option<IndexPhase>>) {
    if let Some(phase) = phase.get() {
        progress(&IndexProgress { phase, current: 0, total: 0, current_file: None });
    }
}
