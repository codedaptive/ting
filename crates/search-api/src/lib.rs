//! Ranked project search and context reads.
use shared_model::{Node, NodeKind};
use std::collections::HashSet;
use std::sync::Arc;

#[cfg(feature = "contracts")]
pub mod contracts;

/// A node and its rank for a query.
#[derive(Debug, Clone, PartialEq)]
pub struct SearchResult {
    pub node: Node,
    pub score: f64,
}


/// A name from the segment vocabulary that still has a definition in the store: the name as indexed, and the kind,
/// file and 1-based start line of its representative definition (the first node of that name, in the store's
/// order, that is not a file or an import).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SegmentMatch {
    pub name: String,
    pub kind: NodeKind,
    pub file_path: String,
    pub start_line: u32,
}

/// Vocabulary and full-text evidence for a query with no hits.
pub struct ExploreMissDiagnostics {
    pub matched: Vec<String>,
    pub unmatched: Vec<String>,
    pub candidates: Vec<String>,
    pub limited: bool,
    pub full_text: bool,
}

/// Context queries use the live catalog and report failed full-text reads.
pub trait ContextRead {
    /// Return ranked context definitions.
    fn context_search_nodes(&self, query: &str, kinds: &[NodeKind], limit: usize) -> Result<Vec<SearchResult>, String>;
    /// Find live definitions for the exact supplied names.
    fn context_exact_matches(&self, names: &[String], kinds: &[NodeKind], limit: usize) -> Result<Vec<SearchResult>, String>;
    /// Verify segment candidates against current definitions.
    fn segment_matches(&self, words: &[String], limit: usize) -> Result<Vec<SegmentMatch>, String>;
    /// Return the first eight verified seed names.
    fn context_segment_seeds(&self, query: &str) -> Result<Vec<String>, String>;
}

/// Explain why a search missed.
pub trait MissRead {
    /// Check bounded, distinct query words against indexed names and available text.
    fn explore_miss_diagnostics(&self, query: &str) -> Result<ExploreMissDiagnostics, String>;
}

/// Read the current ranking policy.
pub trait RankingPaths {
    /// Snapshot configured path penalties for one call.
    fn deprioritized_paths(&self) -> Option<Arc<dyn Fn(&str) -> bool + Send + Sync>>;
}

/// Check whether the index can rule out names.
pub trait NameRead {
    /// Return names absent from both the catalog and full text when available.
    fn unseen_explore_names(&self, names: &[String]) -> Result<Vec<String>, String>;
}

/// Search a project's visible nodes with the requested limits.
pub trait SearchRead: ContextRead + MissRead + RankingPaths + NameRead + Send + Sync {
    /// Search with a count limit, allowing all kinds for an empty filter.
    fn search_nodes(&self, query: &str, kinds: &[NodeKind], limit: usize) -> Result<Vec<SearchResult>, String>;
    /// Apply a JavaScript numeric limit to a ranked search.
    fn search_nodes_js_limit(&self, query: &str, kinds: &[NodeKind], limit: f64) -> Result<Vec<SearchResult>, String>;
    /// Apply the CLI's case-sensitive raw kind filter and numeric limit.
    fn search_nodes_js_limit_raw_kind(&self, query: &str, kind: Option<&str>, limit: f64) -> Result<Vec<SearchResult>, String>;
    /// Whether the project has a readable full-text sidecar.
    fn has_sidecar(&self) -> bool;
    /// Name tokens used to rank definitions in this project.
    fn project_name_tokens(&self) -> Option<&HashSet<String>>;
    /// Whether the segment vocabulary is empty.
    fn is_name_segment_vocab_empty(&self) -> Result<bool, String>;
}
