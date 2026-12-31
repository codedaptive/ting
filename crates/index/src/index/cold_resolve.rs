use std::path::Path;

use super::cold_graph::ColdGraph;
use ::resolve::store_driver::{ColdResolveFailed, StoreResolution};
use ::shared::{Edge, UnresolvedReference};

pub(crate) fn cold_resolve(
    root: &Path,
    graph: &ColdGraph,
    workers: usize,
    batch: usize,
    progress: &mut dyn FnMut(usize),
) -> Result<(StoreResolution, Vec<Edge>, Vec<UnresolvedReference>), ColdResolveFailed> {
    let ctx = ::resolve_base::context::ColdContext::new(
        root,
        &graph.nodes,
        &graph.files,
        &graph.edges,
        &graph.references,
    );
    let out = ::resolve::store_driver::resolve_cold_in_memory(&ctx, &graph.references, workers, batch, progress)?;
    Ok((out.resolution, out.resolved_edges, out.failed_refs))
}
