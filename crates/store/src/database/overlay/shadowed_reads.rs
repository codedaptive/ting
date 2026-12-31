use std::collections::{BTreeSet, HashMap, HashSet};

use ::shared::Node;

use crate::database::keys::{EdgeKey, ReferenceKey};

pub(in crate::database) struct ShadowedReads {
    pub(super) paths: BTreeSet<String>,
    pub(super) stat_paths: BTreeSet<String>,
    pub(super) nodes: Vec<Node>,
    pub(super) layer_by_base: HashMap<String, String>,
    pub(super) base_by_layer: HashMap<String, String>,
    pub(super) node_ids: HashSet<String>,
    pub(super) replaced: Vec<Node>,
    pub(super) replaced_ids: HashSet<String>,
    pub(super) edge_overrides: HashSet<EdgeKey>,
    pub(super) reference_overrides: HashSet<ReferenceKey>,
    pub(super) base_groups: HashMap<ReferenceKey, Vec<Option<i64>>>,
    pub(super) in_place: HashMap<i64, i64>,
    pub(super) in_place_by_base: std::collections::BTreeMap<i64, i64>,
}
