//! Exact context candidates use the existing row-ordered catalog, not a second SQL matcher.
use super::{Candidate, NodeCatalog};
use ::shared_model::NodeKind;
use std::collections::HashSet;
impl NodeCatalog {
    /// Prefer exact matches from distinctive files, keeping the requested kinds and overall limit.
    pub fn context_candidates(
        &self,
        names: &[String],
        kinds: &[NodeKind],
        limit: usize,
    ) -> Vec<Candidate> {
        if names.is_empty() {
            return Vec::new();
        }
        let admitted = |row: &&::graph_data::CatalogNode| kinds.is_empty() || kinds.contains(&row.kind);
        let matching = |name: &str| {
            self.by_lower_name
                .get(&name.to_ascii_lowercase())
                .into_iter()
                .flatten()
                .map(|&i| &self.rows[i])
                .filter(admitted)
                .collect::<Vec<_>>()
        };
        let mut distinctive = HashSet::new();
        for name in names {
            let mut files = Vec::new();
            for row in matching(name) {
                if !files.contains(&row.file_path) {
                    files.push(row.file_path.clone());
                }
                if files.len() >= 100 {
                    break;
                }
            }
            if !files.is_empty() && files.len() < 10 {
                distinctive.extend(files);
            }
        }
        let per_name = 8.max(limit.div_ceil(names.len()));
        let mut seen = HashSet::new();
        let mut all = Vec::new();
        for name in names {
            let mut hits = matching(name)
                .into_iter()
                .take((per_name * 3).max(50))
                .filter(|n| !seen.contains(&n.id))
                .map(|n| Candidate {
                    id: n.id.clone(),
                    score: 1.0
                        + if distinctive.contains(&n.file_path) {
                            20.0
                        } else {
                            0.0
                        },
                })
                .collect::<Vec<_>>();
            hits.sort_by(|a, b| b.score.total_cmp(&a.score));
            for hit in hits.into_iter().take(per_name) {
                seen.insert(hit.id.clone());
                all.push(hit);
            }
        }
        all.sort_by(|a, b| b.score.total_cmp(&a.score));
        all.truncate(limit);
        all
    }
}
