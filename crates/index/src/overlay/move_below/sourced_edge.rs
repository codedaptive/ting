use shared::{Edge, Language};

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct SourcedEdge {
    pub edge: Edge,
    pub file: String,
    pub language: Language,
}
