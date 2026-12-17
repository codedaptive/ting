use crate::{MemoryGraph, Result};
use graph_api::CountReads;
use graph_data::GraphCounts;
use shared_model::{EdgeKind, Language, NodeKind};

fn groups<T: Copy + Eq>(values: &[T], rows: impl Iterator<Item = T> + Clone) -> Vec<(T, usize)> {
    values
        .iter()
        .filter_map(|&v| {
            let count = rows.clone().filter(|&item| item == v).count();
            (count > 0).then_some((v, count))
        })
        .collect()
}

impl CountReads for MemoryGraph {
    fn counts(&self) -> Result<GraphCounts> {
        let rows = self.rows();
        Ok(GraphCounts {
            nodes: rows.nodes.len(),
            edges: rows.edges.len(),
            files: rows.files.len(),
            pending_references: rows.references.iter().filter(|r| r.parked.is_none()).count(),
        })
    }

    fn node_kind_counts(&self) -> Result<Vec<(NodeKind, usize)>> {
        Ok(groups(NodeKind::ALL, self.rows().nodes.iter().map(|(_, n)| n.kind)))
    }

    fn edge_kind_counts(&self) -> Result<Vec<(EdgeKind, usize)>> {
        Ok(groups(EdgeKind::ALL, self.rows().edges.iter().map(|(_, e)| e.kind)))
    }

    fn file_language_counts(&self) -> Result<Vec<(Language, usize)>> {
        Ok(groups(Language::ALL, self.rows().files.values().map(|f| f.language)))
    }

    fn parsed_file_counts(&self) -> Result<Vec<(Language, usize, usize)>> {
        let rows = self.rows();
        let mut counts = vec![];
        for (language, total) in groups(Language::ALL, rows.files.values().map(|f| f.language)) {
            let parsed = rows
                .files
                .values()
                .filter(|f| {
                    f.language == language
                        && (f.node_count > 1
                            || rows.nodes.iter().any(|(_, n)| n.file_path == f.path && n.kind != NodeKind::File))
                })
                .count();
            counts.push((language, total, parsed));
        }
        counts.sort_by_key(|(language, ..)| language.as_str());
        Ok(counts)
    }
}
