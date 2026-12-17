//! `TestIndex`: a real index in a fresh temp folder, written through the store's writer and read through
//! `StoreGraph`. Test-only.

use std::path::Path;

use ::shared::test_support::TempDir;
use ::shared_model::Edge;
use ::shared_model::FileRecord;
use ::shared_model::Node;
use ::store_handle::Store;
use ::graph_data::StoreBatch;

use graph_store::StoreGraph;

/// An index holding some rows, open for reading. Dropping it removes its folder.
pub(super) struct TestIndex {
    /// The reader under test.
    pub(super) graph: StoreGraph,
    dir: TempDir,
}

impl TestIndex {
    /// Write `nodes`, `edges` and `files` in one batch through a writer, close it, and open a reader on the file.
    /// `label` names the test in the folder name.
    pub(super) fn new(label: &str, nodes: &[Node], edges: &[Edge], files: &[FileRecord]) -> TestIndex {
        let dir = TempDir::new(&format!("store-graph-{label}"));
        let path = dir.join(::store_location::DATABASE_FILENAME);
        let writer = Store::open_writer(&path).expect("open the writer");
        let batch = StoreBatch { nodes, edges, references: &[], files };
        writer.write_batch(&batch).expect("write the rows");
        writer.close().expect("close the writer");
        let graph = StoreGraph::open(&path).expect("open the reader");
        TestIndex { graph, dir }
    }

    /// The folder the index is in.
    pub(super) fn folder(&self) -> &Path {
        &self.dir.path
    }
}
