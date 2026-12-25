//! `TestIndex`: a real index in a fresh temp folder, written through the store's writer and read through
//! `StoreGraph`. Test-only.

use std::path::Path;

use ::shared::test_repo::TempDir;
use ::shared::Edge;
use ::shared::FileRecord;
use ::shared::Node;
use ::store::Store;
use ::store::StoreBatch;

use super::store_graph::StoreGraph;

/// An index holding some rows, open for reading. Dropping it removes its folder.
pub(super) struct TestIndex {
    /// The reader under test.
    pub(super) graph: StoreGraph,
    dir: TempDir,
}

impl TestIndex {
    pub(super) fn new(
        label: &str,
        nodes: &[Node],
        edges: &[Edge],
        files: &[FileRecord],
    ) -> TestIndex {
        let dir = TempDir::new(&format!("store-graph-{label}"));
        let path = dir.join(::store::location::DATABASE_FILENAME);
        let writer = Store::open_writer(&path).expect("open the writer");
        let batch = StoreBatch {
            nodes,
            edges,
            references: &[],
            files,
        };
        writer.write_batch(&batch).expect("write the rows");
        writer.fill_search_counts().expect("fill search counts");
        writer.close().expect("close the writer");
        let graph = StoreGraph::open(&path).expect("open the reader");
        TestIndex { graph, dir }
    }

    /// The folder the index is in.
    pub(super) fn folder(&self) -> &Path {
        &self.dir.path
    }
}
