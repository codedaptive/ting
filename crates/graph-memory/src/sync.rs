use crate::{MemoryGraph, Result};
use graph_api::{MetadataWrites, SyncReads, SynthesisWrites};
use graph_data::{StoreBatch, SynthesisReplaceReport};
use shared_model::{Edge, UnresolvedReference};
use std::collections::BTreeSet;

use graph_synthesis::is_synthesized;

impl MetadataWrites for MemoryGraph {
    fn set_metadata(&self, key: &str, value: &str, updated_at: i64) -> Result<()> {
        self.rows().metadata.insert(key.into(), (value.into(), updated_at));
        Ok(())
    }
}

impl SyncReads for MemoryGraph {
    fn metadata(&self, key: &str) -> Result<Option<String>> {
        Ok(self.rows().metadata.get(key).map(|(value, _)| value.clone()))
    }

    fn distinct_node_names(&self) -> Result<Vec<String>> {
        let names: BTreeSet<_> = self.rows().nodes.iter().map(|(_, node)| node.name.clone()).collect();
        Ok(names.into_iter().collect())
    }

    fn pending_references_in_files_after(
        &self,
        files: &[String],
        after: i64,
        limit: usize,
        prerequisites: Option<bool>,
    ) -> Result<Vec<UnresolvedReference>> {
        Ok(self.rows().pending(after, prerequisites)
            .filter(|r| r.file_path.as_ref().is_some_and(|path| files.contains(path)))
            .take(limit).cloned().collect())
    }

    fn has_synthesized_edges_touching_file(&self, path: &str) -> Result<bool> {
        let rows = self.rows();
        let ids: BTreeSet<_> = rows.nodes.iter().filter(|(_, n)| n.file_path == path).map(|(_, n)| &n.id).collect();
        Ok(rows.edges.iter().any(|(_, e)| is_synthesized(e.metadata.as_ref()) && (ids.contains(&e.source) || ids.contains(&e.target))))
    }

    fn was_synthesis_input(&self, path: &str) -> Result<bool> {
        Ok(self.rows().inputs.contains(path))
    }
}

impl SynthesisWrites for MemoryGraph {
    fn replace_synthesized_edges(&self, edges: &[Edge], input_files: &[&str]) -> Result<SynthesisReplaceReport> {
        self.commit(|rows| {
            let before = rows.edges.len();
            rows.edges.retain(|(_, edge)| !is_synthesized(edge.metadata.as_ref()));
            let removed_edges = before - rows.edges.len();
            if removed_edges > 0 {
                rows.content = rows.revision;
            }
            let report = rows.write(&StoreBatch { edges, ..Default::default() });
            rows.inputs = input_files.iter().copied().filter(|p| rows.files.contains_key(*p)).map(str::to_owned).collect();
            SynthesisReplaceReport {
                removed_edges,
                inserted_edges: report.edges,
                duplicate_edges: report.duplicate_edges,
                inputs: rows.inputs.len(),
            }
        })
    }
}
