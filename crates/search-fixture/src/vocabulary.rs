use graph_data::{BatchReport, GraphError, ReplaceReport, StoreBatch};
use graph_api::{FileWrites, SegmentVocabReads};
use name_segments::split_identifier_segments;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Mutex;

/// The vocabulary outlives a file deletion, as it does between prunes.
#[derive(Default)]
pub struct Vocabulary(Mutex<Names>);

#[derive(Default)]
struct Names {
    pairs: BTreeSet<(String, String)>,
    files: BTreeMap<String, String>,
}

impl SegmentVocabReads for Vocabulary {
    fn name_segment_vocab_after(
        &self,
        after: Option<(&str, &str)>,
        limit: usize,
    ) -> Result<Vec<(String, String)>, GraphError> {
        let rows = self.0.lock().unwrap();
        Ok(rows.pairs.iter()
            .filter(|(s, n)| after.is_none_or(|key| (s.as_str(), n.as_str()) > key))
            .take(limit).cloned().collect())
    }
}

impl FileWrites for Vocabulary {
    fn write_batch(&self, batch: &StoreBatch) -> Result<BatchReport, GraphError> {
        Ok(self.replace_file_rows(&[], batch)?.written)
    }

    fn replace_file_rows(&self, paths: &[&str], batch: &StoreBatch) -> Result<ReplaceReport, GraphError> {
        let mut rows = self.0.lock().unwrap();
        let old = rows.files.len();
        rows.files.retain(|_, path| !paths.contains(&path.as_str()));
        let deleted_nodes = old - rows.files.len();
        for node in batch.nodes {
            rows.files.insert(node.id.clone(), node.file_path.clone());
            for segment in split_identifier_segments(&node.name) {
                rows.pairs.insert((segment, node.name.clone()));
            }
        }
        let written = BatchReport { nodes: batch.nodes.len(), ..Default::default() };
        Ok(ReplaceReport { deleted_nodes, written })
    }

    fn delete_file_rows(&self, path: &str) -> Result<usize, GraphError> {
        Ok(self.replace_file_rows(&[path], &StoreBatch::default())?.deleted_nodes)
    }
}
