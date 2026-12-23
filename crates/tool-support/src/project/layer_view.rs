use ::search::search::rank::Fts5CorpusStats;
use std::sync::Arc;

#[derive(Clone, Default)]
pub(crate) struct LayerView {
    pub(crate) ids: Arc<Vec<String>>,
    pub(crate) totals: Option<Fts5CorpusStats>,
}
