use std::collections::{BTreeSet, HashMap, HashSet};

use ::shared::Node;

use super::shadowed_reads::ShadowedReads;
use crate::database::keys::{EdgeKey, ReferenceKey};

impl ShadowedReads {
    pub(in crate::database) fn new(
        paths: BTreeSet<String>,
        nodes: Vec<Node>,
        edge_overrides: HashSet<EdgeKey>,
        reference_overrides: HashSet<ReferenceKey>,
    ) -> Self {
        let node_ids = nodes.iter().map(|node| node.id.clone()).collect();
        ShadowedReads {
            paths,
            stat_paths: BTreeSet::new(),
            nodes,
            node_ids,
            layer_by_base: HashMap::new(),
            base_by_layer: HashMap::new(),
            replaced: Vec::new(),
            replaced_ids: HashSet::new(),
            edge_overrides,
            reference_overrides,
            base_groups: HashMap::new(),
            in_place: HashMap::new(),
            in_place_by_base: Default::default(),
        }
    }
}
