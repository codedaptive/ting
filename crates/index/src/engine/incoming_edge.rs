use ::shared::Edge;
use ::shared::Language;

#[derive(Debug, Clone, PartialEq)]
pub(super) struct IncomingEdge {
    pub(super) edge: Edge,
    pub(super) source_file: String,
    pub(super) source_language: Language,
    pub(super) below: bool,
}
