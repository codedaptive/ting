//! Search a small, ordered set of definitions with optional full-text evidence.
use search_api::{ContextRead, ExploreMissDiagnostics, MissRead, NameRead, RankingPaths, SearchRead, SearchResult, SegmentMatch};
use shared_model::{Node, NodeKind};
use std::collections::HashSet;
use std::sync::Arc;

/// Definitions in fixture order. Equal scores preserve that order.
#[derive(Default)]
pub struct MemorySearch {
    nodes: Vec<Node>,
    sidecar: bool,
    context_error: Option<String>,
    tokens: Option<HashSet<String>>,
}

impl MemorySearch {
    /// Search the supplied definitions without a text index.
    pub fn new(nodes: Vec<Node>) -> Self {
        Self { nodes, ..Self::default() }
    }

    /// Include the definitions' text in searches and absence checks.
    pub fn with_sidecar(mut self) -> Self {
        self.sidecar = true;
        self
    }

    /// Make text context reads fail while the definition catalog remains available.
    pub fn fail_context_search(&mut self, message: impl Into<String>) {
        self.context_error = Some(message.into());
    }

    /// Supply the name tokens used by this fixture.
    pub fn with_tokens(mut self, tokens: HashSet<String>) -> Self {
        self.tokens = Some(tokens);
        self
    }

    fn matches(&self, node: &Node, needle: &str) -> bool {
        node.name.to_lowercase().contains(needle) || self.sidecar &&
            [Some(&node.qualified_name), node.signature.as_ref(), node.docstring.as_ref()]
                .into_iter().flatten().any(|text| text.to_lowercase().contains(needle))
    }

    fn select(&self, kinds: &[NodeKind], limit: usize, include: impl Fn(&Node) -> bool) -> Vec<SearchResult> {
        self.nodes.iter().filter(|n| kinds.is_empty() || kinds.contains(&n.kind))
            .filter(|n| include(n)).take(limit)
            .map(|node| SearchResult { node: node.clone(), score: 1.0 }).collect()
    }
}

impl SearchRead for MemorySearch {
    fn search_nodes(&self, query: &str, kinds: &[NodeKind], limit: usize) -> Result<Vec<SearchResult>, String> {
        let needle = query.trim().to_lowercase();
        Ok(self.select(kinds, limit, |node| !needle.is_empty() && self.matches(node, &needle)))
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

    fn has_sidecar(&self) -> bool { self.sidecar }

    fn project_name_tokens(&self) -> Option<&HashSet<String>> { self.tokens.as_ref() }

    fn is_name_segment_vocab_empty(&self) -> Result<bool, String> { Ok(self.nodes.is_empty()) }
}

impl ContextRead for MemorySearch {
    fn context_search_nodes(&self, query: &str, kinds: &[NodeKind], limit: usize) -> Result<Vec<SearchResult>, String> {
        if let Some(error) = &self.context_error {
            return Err(error.clone());
        }
        self.search_nodes(query, kinds, limit)
    }

    fn context_exact_matches(&self, names: &[String], kinds: &[NodeKind], limit: usize) -> Result<Vec<SearchResult>, String> {
        Ok(self.select(kinds, limit, |node| names.iter().any(|n| n.eq_ignore_ascii_case(&node.name))))
    }

    fn segment_matches(&self, words: &[String], limit: usize) -> Result<Vec<SegmentMatch>, String> {
        let mut seen = HashSet::new();
        Ok(self.nodes.iter().filter(|n| !matches!(n.kind, NodeKind::File | NodeKind::Import))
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
    fn unseen_explore_names(&self, names: &[String]) -> Result<Vec<String>, String> {
        if !self.sidecar {
            return Ok(Vec::new());
        }
        let mut seen = HashSet::new();
        Ok(names.iter().filter(|name| !name.is_empty() && name.encode_utf16().count() <= 128)
            .filter(|name| seen.insert(*name)).take(16).filter(|name| {
                let member = name.split("::").flat_map(|s| s.split('.')).last().unwrap_or("").replace('"', "");
                !member.is_empty() && !self.nodes.iter().any(|n| self.matches(n, &member.to_lowercase()))
            }).cloned().collect())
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
        let candidates = self.nodes.iter().filter(|n| checked.iter().any(|w| n.name.to_lowercase().contains(w)))
            .filter(|n| names.insert(&n.name)).take(12).map(|n| n.name.clone()).collect();
        let (matched, unmatched) = checked.into_iter().partition(|w| self.nodes.iter().any(|n| self.matches(n, w)));
        Ok(ExploreMissDiagnostics { matched, unmatched, candidates, limited, full_text: self.sidecar || words.is_empty() })
    }
}
