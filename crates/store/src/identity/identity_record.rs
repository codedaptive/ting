use super::{GraphIdentityFields, OwnGeneration, OwnGenerationInputs};
use crate::layer_file::LayerBelow;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IdentityRecord {
    Graph(GraphIdentityFields),
    Own {
        generation: OwnGeneration,
        inputs: OwnGenerationInputs,
        layers_below: Vec<LayerBelow>,
    },
}
