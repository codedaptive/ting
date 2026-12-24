use std::collections::{BTreeMap, HashMap};

use super::path_state::PathState;
use crate::database::keys::{EdgeKey, ReferenceKey};

#[derive(Default)]
pub(super) struct HiddenRegion {
    pub paths: BTreeMap<String, PathState>,
    pub ids: BTreeMap<String, bool>,
    pub pairs: HashMap<String, Vec<String>>,
    pub edge_keys: HashMap<EdgeKey, (bool, bool)>,
    pub reference_keys: HashMap<ReferenceKey, bool>,
    pub gave_up: bool,
}
