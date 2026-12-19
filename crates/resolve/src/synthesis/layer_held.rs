use std::collections::BTreeSet;

use ::shared::Node;

pub(crate) struct LayerHeld {
    pub(crate) paths: BTreeSet<String>,
    pub(crate) nodes: Vec<Node>,
}
