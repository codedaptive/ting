use ::search::search::rank::ViewTotals;
use std::sync::Arc;

#[derive(Clone)]
pub(crate) struct LayerView {
    pub(crate) ids: Arc<Vec<String>>,
    pub(crate) totals: ViewTotals,
}
