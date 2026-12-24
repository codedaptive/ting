use crate::database::index_state::index_completion::IndexCompletion;
use crate::database::index_state::layer_origin::LayerOrigin;
use crate::database::layered::LayerId;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayerState {
    pub layer: LayerId,
    pub recorded_revision: Option<String>,
    pub writes: u64,
    pub completion: IndexCompletion,
    pub origin: Option<LayerOrigin>,
}
