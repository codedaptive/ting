use std::cell::Cell;
use std::path::Path;

use super::cold_graph_from_bundles::cold_graph_from_bundles;
use super::cold_route::ColdRoute;
use super::cold_search_nodes::cold_search_nodes;
use super::fill_pending_search_counts::fill_pending_search_counts;
use super::link_after_write::link_after_write;
use super::link_and_prune::link_and_prune;
use super::link_cold_in_memory::link_cold_in_memory;
use super::rebuild_search_beside::rebuild_search_beside;
use super::rebuild_search_beside_nodes::rebuild_search_beside_nodes;
use super::{flush_bundles, FileBundle, IndexOptions, IndexPhase, IndexProgress, IndexResult};
use ::search::SearchSink;
use ::store::{BatchReport, Store, StoreError};

#[allow(clippy::too_many_arguments)]
pub(super) fn link_extraction(
    store: &Store,
    root: &Path,
    options: &IndexOptions,
    fresh: bool,
    indexed_at: i64,
    result: &mut IndexResult,
    progress: &mut dyn FnMut(&IndexProgress),
    search: &mut (dyn SearchSink + Send),
    phase: &Cell<Option<IndexPhase>>,
    route: ColdRoute,
    mut buffer: Vec<FileBundle>,
    write: &mut dyn FnMut(&[FileBundle]) -> Result<BatchReport, StoreError>,
    mut written: usize,
) -> Result<Option<String>, StoreError> {
    let cancelled = result.cancelled;
    let warning = match route {
        ColdRoute::InMemory | ColdRoute::Flush => {
            let nodes = cold_search_nodes(&buffer);
            let graph = (route == ColdRoute::InMemory).then(|| {
                let graph = cold_graph_from_bundles(std::mem::take(&mut buffer));
                result.references_stored = graph.references.len();
                graph
            });
            let (linked, warning) = rebuild_search_beside_nodes(store, search, nodes, progress, phase, |progress| {
                let linked = if let Some(graph) = graph {
                    link_cold_in_memory(store, root, options, graph, indexed_at, result, progress)
                } else {
                    let mut write_first = |result: &mut IndexResult, progress: &mut dyn FnMut(&IndexProgress)| {
                        flush_bundles(&mut buffer, write, result, &mut written, progress)
                    };
                    link_after_write(store, root, options, fresh, indexed_at, result, progress, &mut write_first)
                };
                if cancelled {
                    linked
                } else {
                    linked.and_then(|()| fill_pending_search_counts(store).map(|_| ()))
                }
            });
            linked?;
            warning
        }
        ColdRoute::Discard | ColdRoute::Streamed => {
            if route == ColdRoute::Discard {
                buffer.clear();
            }
            let (linked, warning) = rebuild_search_beside(store, search, progress, phase, |progress| {
                link_and_prune(store, root, options, fresh, indexed_at, result, progress);
                if cancelled {
                    Ok(())
                } else {
                    fill_pending_search_counts(store).map(|_| ())
                }
            });
            linked?;
            warning
        }
    };
    Ok(warning)
}
