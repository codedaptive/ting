use crate::{MemoryGraph, Result};
use graph_api::{DominantFileResult, FileReads};
use shared_files::{is_generated_file, is_test_file};
use shared_model::{FileRecord, Language, Node, NodeKind};
use std::collections::{BTreeMap, HashMap};

impl FileReads for MemoryGraph {
    fn all_files(&self) -> Result<Vec<FileRecord>> {
        Ok(self.0.borrow().files.values().cloned().collect())
    }
    fn file_by_path(&self, path: &str) -> Result<Option<FileRecord>> {
        Ok(self.0.borrow().files.get(path).cloned())
    }
    fn file_hashes(&self) -> Result<Vec<(String, String)>> {
        Ok(self.0.borrow().files.values().map(|f| (f.path.clone(), f.content_hash.clone())).collect())
    }
    fn cobol_files_by_stem(&self, member: &str) -> Result<Vec<Node>> {
        let stem = format!("{}.", member.to_ascii_lowercase());
        Ok(self.matching(|n| {
            n.language == Language::Cobol && n.kind == NodeKind::File && n.name.to_ascii_lowercase().starts_with(&stem)
        }))
    }
    fn dominant_file(&self) -> Result<Option<DominantFileResult>> {
        let rows = self.0.borrow();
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
            .filter(|(path, _)| {
                !is_generated_file(path)
                    && !is_test_file(path)
                    && !path.rsplit('/').skip(1).any(|dir| dir.eq_ignore_ascii_case("__test__"))
                    && rows.files.get(*path).and_then(|f| f.generated) != Some(true)
            })
            .collect();
        ranked.sort_by_key(|&(_, count)| std::cmp::Reverse(count));
        Ok(ranked.first().filter(|(_, count)| *count >= 20).map(|&(path, edge_count)| DominantFileResult {
            file_path: path.clone(),
            edge_count,
            next_edge_count: ranked.get(1).map_or(0, |&(_, count)| count),
        }))
    }
}
