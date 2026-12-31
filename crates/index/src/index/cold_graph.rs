use ::shared::{Edge, FileRecord, Node, UnresolvedReference};

pub(crate) struct ColdGraph {
    pub(crate) nodes: Vec<Node>,
    pub(crate) edges: Vec<Edge>,
    pub(crate) references: Vec<UnresolvedReference>,
    pub(crate) files: Vec<FileRecord>,
    pub(crate) bundles: usize,
}
