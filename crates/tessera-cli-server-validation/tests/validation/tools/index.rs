//! `written`: rows written through the store's writer, read back through `StoreGraph`.

use ::shared_model::Edge;
use ::shared_model::FileRecord;
use ::shared_model::Node;
use ::store_handle::Store;
use ::graph_data::StoreBatch;
use ::graph_store::StoreGraph;

use ::shared::test_support::TempDir;

use super::index_path::index_path;

/// Write `nodes`, `edges` and `files` into a new index in a temp folder (one `write_batch` per file path, as the
/// builder writes, nodes and edges with the batch of their source's file), close the writer, and open a reader.
/// The folder lives as long as the returned `TempDir`.
pub fn written(
    label: &str,
    nodes: &[Node],
    edges: &[Edge],
    files: &[FileRecord],
) -> (TempDir, StoreGraph) {
    let dir = TempDir::new(label);
    let writer = Store::open_writer(&index_path(&dir)).expect("open the writer");
    let mut paths: Vec<&str> = nodes.iter().map(|n| n.file_path.as_str()).collect();
    paths.sort_unstable();
    paths.dedup();
    for path in paths {
        let file_nodes: Vec<Node> = nodes
            .iter()
            .filter(|n| n.file_path == path)
            .cloned()
            .collect();
        let file_edges: Vec<Edge> = edges
            .iter()
            .filter(|e| file_nodes.iter().any(|n| n.id == e.source))
            .cloned()
            .collect();
        let file_records: Vec<FileRecord> =
            files.iter().filter(|f| f.path == path).cloned().collect();
        let batch = StoreBatch {
            nodes: &file_nodes,
            edges: &file_edges,
            references: &[],
            files: &file_records,
        };
        writer.write_batch(&batch).expect("write a file's rows");
    }
    writer.close().expect("close the writer");
    let graph = StoreGraph::open(&index_path(&dir)).expect("open the reader");
    (dir, graph)
}
