use resolve::DefinitionReach;
use shared::{Language, Node};
use store::{EdgeKey, StoreError};
use super::SourcedEdge;
use std::collections::BTreeSet;
use store::layer_file::LayerBelow;

pub(crate) struct MoveInputs<'a> {
    pub below_now: &'a [LayerBelow],
    pub moved: Option<&'a BTreeSet<String>>,
    pub own_blob: &'a dyn Fn(&str) -> Option<String>,
    pub below_blob: &'a dyn Fn(&str) -> Option<String>,
    pub nodes_below_then: &'a dyn Fn(&str) -> Vec<Node>,
    pub nodes_below_now: &'a dyn Fn(&str) -> Vec<Node>,
    pub layer_nodes_before: &'a dyn Fn(&str) -> Vec<Node>,
    pub layer_nodes_after: &'a dyn Fn(&str) -> Vec<Node>,
    pub node_file: &'a dyn Fn(&str) -> Option<String>,
    pub begin: &'a dyn Fn() -> Result<(), StoreError>,
    pub held_edges: &'a [SourcedEdge],
    pub hidden_edge_then: &'a dyn Fn(&EdgeKey) -> Result<SourcedEdge, StoreError>,
    pub edges_below_now_into: &'a dyn Fn(&[String]) -> Result<Vec<SourcedEdge>, StoreError>,
    pub delta_below: &'a BTreeSet<String>,
    pub reach: &'a DefinitionReach,
    pub layer_delta_before: &'a BTreeSet<String>,
    pub layer_delta_after: &'a BTreeSet<String>,
    pub layer_view_changed_definition_names: &'a BTreeSet<String>,
    pub moved_parked_keys: BTreeSet<String>,
    pub moved_reference_names: &'a BTreeSet<String>,
    pub layer_reference_names: &'a BTreeSet<String>,
    pub reference_languages: &'a BTreeSet<Language>,
    pub config_languages_moved: &'a BTreeSet<Language>,
    pub layer_view_changed_config_languages: &'a BTreeSet<Language>,
    pub config_languages_before: &'a BTreeSet<Language>,
    pub config_languages_after: &'a BTreeSet<Language>,
    pub config_files_before: &'a BTreeSet<String>,
    pub config_files_after: &'a BTreeSet<String>,
}
