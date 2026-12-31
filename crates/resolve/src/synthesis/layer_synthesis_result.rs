use std::collections::BTreeSet;

use ::shared::Edge;

pub(crate) struct LayerSynthesis {
    pub(crate) edges: Vec<Edge>,
    pub(crate) inputs: Vec<String>,
    pub(crate) unheld_inputs: BTreeSet<String>,
}
