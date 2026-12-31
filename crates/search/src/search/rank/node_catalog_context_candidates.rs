use super::answer_key_page::answer_key_page;
use super::{Candidate, NodeCatalog};
use ::shared::{Node, NodeKind};
use std::collections::HashSet;
impl NodeCatalog {
    pub fn context_candidates(
        &self,
        names: &[String],
        kinds: &[NodeKind],
        limit: usize,
        nodes_of: &dyn Fn(&[&str]) -> Result<Vec<Node>, String>,
    ) -> Result<Vec<Candidate>, String> {
        if names.is_empty() {
            return Ok(Vec::new());
        }
        let matching = |name: &str| {
            self.by_lower_name
                .get(&name.to_ascii_lowercase())
                .into_iter()
                .flatten()
                .copied()
                .filter(|&at| kinds.is_empty() || kinds.contains(&self.rows[at].kind))
                .collect::<Vec<_>>()
        };
        let mut distinctive = HashSet::new();
        for name in names {
            let mut files = Vec::new();
            for at in matching(name) {
                let file_path = &self.rows[at].file_path;
                if !files.contains(file_path) {
                    files.push(file_path.clone());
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
            let mut hits = answer_key_page(
                self,
                [matching(name)],
                0,
                (per_name * 3).max(50),
                nodes_of,
            )?
            .into_iter()
            .map(|at| &self.rows[at])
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
        Ok(all)
    }
}
