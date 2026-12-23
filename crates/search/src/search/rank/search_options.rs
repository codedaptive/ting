use std::collections::HashSet;
use std::sync::Arc;

use super::Fts5CorpusStats;
use ::shared::Language;
use ::shared::NodeKind;

#[derive(Clone)]
pub struct SearchOptions {
    pub kinds: Vec<NodeKind>,
    pub unknown_kind: bool,
    pub languages: Vec<Language>,
    pub limit: usize,
    pub offset: usize,
    pub project_name_tokens: Option<HashSet<String>>,
    pub deprioritized: Option<Arc<dyn Fn(&str) -> bool + Send + Sync>>,
    pub layer_node_ids: Option<Arc<Vec<String>>>,
    pub view_totals: Option<Fts5CorpusStats>,
}
