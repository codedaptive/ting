use std::cell::Cell;

use super::rebuild_search_beside_nodes::{pulse, rebuild_search_beside_nodes};
use super::{IndexPhase, IndexProgress};
use crate::{sink_warning, store_nodes_with};
use ::search::SearchSink;
use ::store::Store;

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
    rebuild_search_beside_nodes(store, search, nodes, progress, phase, during)
}
