use super::{key_moves::KeyMoves, path_writes::PathWrites, MovedPathClasses};
use shared::Language;
use super::SourcedEdge;
use std::collections::BTreeSet;
use store::layer_file::{EdgeOverride, LayerBelow, OverrideCause, ReferenceOverride};

#[derive(Debug, PartialEq)]
pub(crate) struct MoveWork {
    pub classes: MovedPathClasses,
    pub dropped_edge_overrides: Vec<EdgeOverride>,
    pub dropped_reference_overrides: Vec<ReferenceOverride>,
    pub edges_back: Vec<SourcedEdge>,
    pub hidden_back: Vec<SourcedEdge>,
    pub unpaired_incoming: Vec<SourcedEdge>,
    pub key_moves: KeyMoves,
    pub path_writes: PathWrites,
    pub causes_left: Vec<OverrideCause>,
    pub resolve_names: BTreeSet<String>,
    pub resolve_languages: BTreeSet<Language>,
    pub record_last: Vec<LayerBelow>,
}
