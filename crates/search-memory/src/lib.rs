//! Search a small, ordered set of definitions without a sidecar.
use search_api::{ContextRead, ExploreMissDiagnostics, MissRead, NameRead, RankingPaths, SearchRead, SearchResult, SegmentMatch};
use shared_model::{Node, NodeKind};
use std::collections::HashSet;
use std::sync::Arc;

/// Definitions in fixture order. Equal scores preserve that order.
#[derive(Default)]
pub struct MemorySearch(pub Vec<Node>);

impl MemorySearch {
    fn select(&self, kinds: &[NodeKind], limit: usize, include: impl Fn(&str) -> bool) -> Vec<SearchResult> {
        self.0.iter().filter(|n| kinds.is_empty() || kinds.contains(&n.kind))
            .filter(|n| include(&n.name)).take(limit)
            .map(|node| SearchResult { node: node.clone(), score: 1.0 }).collect()
    }
}

impl SearchRead for MemorySearch {
    fn search_nodes(&self, query: &str, kinds: &[NodeKind], limit: usize) -> Result<Vec<SearchResult>, String> {
        let needle = query.trim().to_lowercase();
        Ok(self.select(kinds, limit, |name| !needle.is_empty() && name.to_lowercase().contains(&needle)))
    }

    fn search_nodes_js_limit(&self, query: &str, kinds: &[NodeKind], limit: f64) -> Result<Vec<SearchResult>, String> {
        if !limit.is_finite() || limit.fract() != 0.0 {
            return Err("datatype mismatch".into());
        }
        self.search_nodes(query, kinds, limit as usize)
    }

    fn search_nodes_js_limit_raw_kind(&self, query: &str, kind: Option<&str>, limit: f64) -> Result<Vec<SearchResult>, String> {
        let kinds = match kind {
            None | Some("") => Vec::new(),
            Some(k) => match k.parse() {
                Ok(value) => vec![value],
                Err(_) => return self.search_nodes_js_limit(query, &[], limit).map(|_| Vec::new()),
            },
        };
        self.search_nodes_js_limit(query, &kinds, limit)
    }

    fn has_sidecar(&self) -> bool { false }

    fn project_name_tokens(&self) -> Option<&HashSet<String>> { None }

    fn is_name_segment_vocab_empty(&self) -> Result<bool, String> { Ok(self.0.is_empty()) }
}

impl ContextRead for MemorySearch {
    fn context_search_nodes(&self, query: &str, kinds: &[NodeKind], limit: usize) -> Result<Vec<SearchResult>, String> {
        self.search_nodes(query, kinds, limit)
    }

    fn context_exact_matches(&self, names: &[String], kinds: &[NodeKind], limit: usize) -> Result<Vec<SearchResult>, String> {
        Ok(self.select(kinds, limit, |name| names.iter().any(|n| n.eq_ignore_ascii_case(name))))
    }

    fn segment_matches(&self, words: &[String], limit: usize) -> Result<Vec<SegmentMatch>, String> {
        let mut seen = HashSet::new();
        Ok(self.0.iter().filter(|n| !matches!(n.kind, NodeKind::File | NodeKind::Import))
             .filter(|n| {
                let name = n.name.to_lowercase();
                words.iter().filter(|w| name.contains(&w.to_lowercase())).collect::<HashSet<_>>().len() >= 2
            })
            .filter(|n| seen.insert(&n.name)).take(limit)
            .map(|n| SegmentMatch {
                name: n.name.clone(), kind: n.kind, file_path: n.file_path.clone(), start_line: n.start_line,
            }).collect())
    }

    fn context_segment_seeds(&self, query: &str) -> Result<Vec<String>, String> {
        let words = query.split_whitespace().map(String::from).collect::<Vec<_>>();
        Ok(self.segment_matches(&words, 8)?.into_iter().map(|m| m.name).collect())
    }
}

impl RankingPaths for MemorySearch {
    fn deprioritized_paths(&self) -> Option<Arc<dyn Fn(&str) -> bool + Send + Sync>> { None }
}

impl NameRead for MemorySearch {
    fn unseen_explore_names(&self, _: &[String]) -> Result<Vec<String>, String> {
        // Without a sidecar there is no evidence that a name is absent from full text.
        Ok(Vec::new())
    }
}

impl MissRead for MemorySearch {
    fn explore_miss_diagnostics(&self, query: &str) -> Result<ExploreMissDiagnostics, String> {
        let mut seen = HashSet::new();
        let words: Vec<_> = query.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty())
            .map(str::to_lowercase).filter(|w| seen.insert(w.clone())).collect();
        let checked: Vec<_> = words.iter().filter(|w| w.encode_utf16().count() <= 64).take(16).cloned().collect();
        let limited = words.len() != checked.len();
        let mut names = HashSet::new();
        let candidates = self.0.iter().filter(|n| checked.iter().any(|w| n.name.to_lowercase().contains(w)))
            .filter(|n| names.insert(&n.name)).take(12).map(|n| n.name.clone()).collect();
        let (matched, unmatched) = checked.into_iter().partition(|w| self.0.iter().any(|n| n.name.to_lowercase().contains(w)));
        Ok(ExploreMissDiagnostics { matched, unmatched, candidates, limited, full_text: false })
    }
}
