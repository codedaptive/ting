use graph_api::{EdgeReads, FileReads, FileWrites, MetadataWrites, NodeReads};
use graph_data::{GraphError, StoreBatch};
use graph_data::status::WRITE_COUNT_KEY;
use graph_memory::{InMemoryGraph, MemoryGraph};
use search_memory::MemorySearch;

/// All the views of a single completed job.
#[derive(Default)]
pub(super) struct Version {
    pub graph: MemoryGraph,
    pub reader: InMemoryGraph,
    pub search: MemorySearch,
}

impl Version {
    pub fn build(rows: &StoreBatch<'_>, jobs: u64, sidecar: bool) -> Result<Self, GraphError> {
        let graph = MemoryGraph::default();
        graph.write_batch(rows)?;
        if jobs > 0 {
            graph.set_metadata(WRITE_COUNT_KEY, &jobs.to_string(), 1000)?;
        }
        graph.checkpoint();
        let ids: Vec<_> = rows.nodes.iter().map(|n| n.id.as_str()).collect();
        let nodes = graph.nodes_by_ids(&ids)?;
        let search = MemorySearch::new(nodes.clone());
        let reader = InMemoryGraph::new(nodes, graph.edges_of_kind(&[])?, graph.all_files()?);
        Ok(Self { graph, reader, search: if sidecar { search.with_sidecar() } else { search } })
    }
}
