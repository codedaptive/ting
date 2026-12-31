use ::shared::Node;

#[derive(Default)]
pub(crate) struct LayerReach {
    pub(crate) nodes: Vec<Node>,
    pub(crate) files: Vec<String>,
}
