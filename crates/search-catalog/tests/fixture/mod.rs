use graph_api::{FileWrites, StoreBatch};
use graph_memory::MemoryGraph;
use search_catalog::NodeCatalog;
use search_fixture::Vocabulary;
use shared_model::Node;

pub(super) fn catalog(nodes: &[Node]) -> NodeCatalog {
    let store = MemoryGraph::default();
    let vocabulary = Vocabulary::default();
    let batch = StoreBatch { nodes, ..Default::default() };
    store.write_batch(&batch).unwrap();
    vocabulary.write_batch(&batch).unwrap();
    let mut catalog = NodeCatalog::default();
    catalog.refresh(&store, &vocabulary).unwrap();
    catalog
}
