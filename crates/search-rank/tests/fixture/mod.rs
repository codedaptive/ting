use graph_api::FileWrites;
use graph_data::StoreBatch;
use graph_memory::MemoryGraph;
use search_fixture::{Corpus, Vocabulary};
use shared_model::Node;

pub(super) struct RankIndex {
    pub(super) store: MemoryGraph,
    pub(super) vocabulary: Vocabulary,
    pub(super) reader: Option<Corpus>,
}

impl RankIndex {
    pub(super) fn new(nodes: &[Node], sidecar: bool) -> Self {
        let store = MemoryGraph::default();
        let vocabulary = Vocabulary::default();
        let batch = StoreBatch { nodes, ..Default::default() };
        store.write_batch(&batch).unwrap();
        vocabulary.write_batch(&batch).unwrap();
        Self { store, vocabulary, reader: sidecar.then(|| Corpus::new(nodes)) }
    }
}
