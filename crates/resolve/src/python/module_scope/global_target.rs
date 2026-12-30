use ::shared::Node;

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum GlobalTarget {
    NotGlobal,
    NoTarget,
    Node(Node, Vec<String>),
}
