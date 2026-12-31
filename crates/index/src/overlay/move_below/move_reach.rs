use std::collections::BTreeSet;

use ::shared::Language;

#[derive(Debug, Clone, Default)]
pub(crate) struct MoveReach {
    pub moved: BTreeSet<String>,
    pub layer_holds_a_moved_path: bool,
    pub held_key_node_files: Vec<Option<String>>,
    pub override_source_files: Vec<Option<String>>,
    pub moved_references_in_reach: bool,
    pub delta_names: BTreeSet<String>,
    pub layer_reference_names: BTreeSet<String>,
    pub reach_names: BTreeSet<String>,
    pub config_languages_moved: BTreeSet<Language>,
    pub reference_languages: BTreeSet<Language>,
}
