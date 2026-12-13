//! Explore's miss diagnostics: vocabulary segments checked against live nodes, and FTS prefixes, explain a miss
//! independently of ranking and focus filters.

use std::sync::PoisonError;

use crate::IndexedProject;
use search::search::js_length;

impl IndexedProject {
    pub fn explore_miss_diagnostics(&self, query: &str) -> Result<ExploreMissDiagnostics, String> {
        let re = regex::Regex::new(r"[\p{L}\p{N}]+").map_err(|e| e.to_string())?;
        let mut words = Vec::new();
        for word in re.find_iter(query).map(|m| m.as_str().to_lowercase()) {
            if !words.contains(&word) {
                words.push(word);
            }
        }
        let checked = words.iter().filter(|w| js_length(w) <= 64).take(16).cloned().collect::<Vec<_>>();
        let limited = checked.len() != words.len();
        let (segment_candidates, segment_matches) = {
            let mut catalog = self.catalog.lock().unwrap_or_else(PoisonError::into_inner);
            catalog.refresh(self.graph.store())?;
            let candidates = catalog.segment_candidate_names(&checked, 12);
            let matched = checked
                .iter()
                .map(|word| !catalog.segment_candidate_names(std::slice::from_ref(word), 1).is_empty())
                .collect::<Vec<_>>();
            (candidates, matched)
        };
        let mut out = ExploreMissDiagnostics {
            matched: Vec::new(),
            unmatched: Vec::new(),
            candidates: segment_candidates,
            limited,
            full_text: true,
        };
        for (i, word) in checked.iter().enumerate() {
            let fts = self.indexed_word_matches(word, false, 1)?;
            if fts.is_none() {
                out.full_text = false;
            }
            if segment_matches[i] || fts.as_ref().is_some_and(|r| !r.is_empty()) {
                out.matched.push(word.clone());
            } else {
                out.unmatched.push(word.clone());
            }
        }
        let mut fts_candidates = Vec::new();
        for word in &checked {
            if let Some(nodes) = self.indexed_word_matches(word, true, 12)? {
                fts_candidates.extend(nodes);
            }
        }
        // The union's full-text arm is in row order, not per-word ranking order.
        let ids = fts_candidates.iter().map(|n| n.id.clone()).collect::<Vec<_>>();
        let ids = {
            let catalog = self.catalog.lock().unwrap_or_else(PoisonError::into_inner);
            catalog.ordered_live_ids(ids)
        };
        let by_id = fts_candidates
            .into_iter()
            .map(|n| (n.id.clone(), n.name))
            .collect::<std::collections::HashMap<_, _>>();
        out.candidates.extend(ids.into_iter().take(12).filter_map(|id| by_id.get(&id).cloned()));
        let mut names = Vec::new();
        for name in out.candidates {
            if !names.contains(&name) {
                names.push(name);
            }
        }
        names.truncate(12);
        out.candidates = names;
        Ok(out)
    }
}

pub struct ExploreMissDiagnostics {
    pub matched: Vec<String>,
    pub unmatched: Vec<String>,
    pub candidates: Vec<String>,
    pub limited: bool,
    pub full_text: bool,
}
