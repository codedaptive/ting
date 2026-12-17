use crate::{MemoryGraph, Result};
use shared_files::useful_file;
use graph_data::DominantFileResult;
use graph_api::FileReads;
use shared_model::{FileRecord, Language, Node, NodeKind};
use std::collections::{BTreeMap, HashMap};

impl FileReads for MemoryGraph {
    fn all_files(&self) -> Result<Vec<FileRecord>> {
        Ok(self.rows().files.values().cloned().collect())
    }
    fn file_by_path(&self, path: &str) -> Result<Option<FileRecord>> {
        Ok(self.rows().files.get(path).cloned())
    }
    fn file_hashes(&self) -> Result<Vec<(String, String)>> {
        Ok(self.rows().files.values().map(|f| (f.path.clone(), f.content_hash.clone())).collect())
    }
    fn cobol_files_by_stem(&self, member: &str) -> Result<Vec<Node>> {
        let stem = format!("{}.", member.to_ascii_lowercase());
        Ok(self.matching(|n| {
            n.language == Language::Cobol && n.kind == NodeKind::File && n.name.to_ascii_lowercase().starts_with(&stem)
        }))
    }
    fn dominant_file(&self) -> Result<Option<DominantFileResult>> {
        let rows = self.rows();
        let paths: HashMap<_, _> = rows.nodes.iter().map(|(_, n)| (&n.id, &n.file_path)).collect();
        let mut counts = BTreeMap::new();
        for (_, e) in &rows.edges {
            if let Some(&path) = paths.get(&e.source) {
                if paths.get(&e.target) == Some(&path) {
                    *counts.entry(path).or_insert(0usize) += 1;
                }
            }
        }
        let mut ranked: Vec<_> = counts
            .into_iter()
            .filter(|(path, _)| useful_file(path, rows.files.get(*path).and_then(|f| f.generated) == Some(true)))
            .map(|(path, count)| (path.as_str(), count))
            .collect();
        ranked.sort_by_key(|&(_, count)| std::cmp::Reverse(count));
        Ok(graph_data::dominant_file(ranked))
    }
}
