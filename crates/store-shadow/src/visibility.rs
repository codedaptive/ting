use crate::ShadowedReads;
use graph_data::EdgeKey;
use graph_data::ReferenceKey;
use shared_model::Edge;
use shared_model::Node;
use shared_model::UnresolvedReference;
use std::collections::BTreeSet;
use std::collections::HashMap;
use std::collections::HashSet;

impl ShadowedReads {
    /// Whether the base edge is hidden: an endpoint is hidden by its path, or its key is overridden.
    pub fn hides_edge(&self, edge: &Edge) -> bool {
        self.hides_node(&edge.source)
            || self.hides_node(&edge.target)
            || self.edge_overrides.contains(&EdgeKey::from(edge))
    }
}

impl ShadowedReads {
    /// Whether the base node `id` is hidden by its path, and with it its edges and references.
    pub fn hides_node(&self, id: &str) -> bool {
        self.node_ids.contains(id)
    }
}

impl ShadowedReads {
    /// Whether the base row of node `id` is left out of the stack's node rows: hidden by its path, or replaced.
    pub fn hides_node_row(&self, id: &str) -> bool {
        self.hides_node(id) || self.replaces_node(id)
    }
}

impl ShadowedReads {
    /// Whether the base's file record at `path` is hidden: the overlay holds a record or a tombstone there. The
    /// base's content at a shadowed path is hidden only when `hides_content` says so.
    pub fn hides_path(&self, path: &str) -> bool {
        self.paths.contains(path)
    }
}

impl ShadowedReads {
    /// Whether the base reference is hidden: it is from a node hidden by its path, or its key is overridden.
    pub fn hides_reference(&self, reference: &UnresolvedReference) -> bool {
        self.hides_node(&reference.from_node_id) || self.reference_overrides.contains(&ReferenceKey::from(reference))
    }
}

impl ShadowedReads {
    /// The overlay row id of the in-place row that answers as the base reference `base_id` (`in_place` read backwards),
    /// or `None` when no overlay row answers in its place. `in_place_references` pairs each base row with at most one
    /// overlay row, so the answer is unique; the map is a few rows, so it is scanned.
    pub fn in_place_local(&self, base_id: i64) -> Option<i64> {
        self.in_place.iter().find(|(_, base)| **base == base_id).map(|(local, _)| *local)
    }
}

impl ShadowedReads {
    /// The set hiding `paths`, the base `nodes` at them, and the overridden edge and reference keys; no stat path,
    /// nothing replaced and nothing in place yet (`with_stat_paths`, `with_replaced`, `with_in_place`).
    pub fn new(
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
            replaced: Vec::new(),
            replaced_ids: HashSet::new(),
            edge_overrides,
            reference_overrides,
            in_place: HashMap::new(),
        }
    }
}

impl ShadowedReads {
    /// Whether an overlay node replaces the row of the base node `id` (its edges and references stay).
    pub fn replaces_node(&self, id: &str) -> bool {
        self.replaced_ids.contains(id)
    }
}

impl ShadowedReads {
    /// This set with `in_place`: the overlay row id of each overlay reference that answers at a base reference's
    /// position, mapped to that base row's id.
    pub fn with_in_place(self, in_place: HashMap<i64, i64>) -> Self {
        ShadowedReads { in_place, ..self }
    }
}

impl ShadowedReads {
    /// This set with `replaced`: base nodes whose id the overlay holds, each hiding its own base row only. A node
    /// the set already hides by its path stays hidden by its path (with its edges and references) and is left out.
    pub fn with_replaced(self, replaced: Vec<Node>) -> Self {
        let replaced: Vec<Node> = replaced.into_iter().filter(|node| !self.node_ids.contains(&node.id)).collect();
        let replaced_ids: HashSet<String> = replaced.iter().map(|node| node.id.clone()).collect();
        ShadowedReads { replaced, replaced_ids, ..self }
    }
}

impl ShadowedReads {
    /// This set with `stat_paths`: the shadowed paths whose overlay record is a stat record, so the base's content
    /// there stays visible. The caller leaves those paths' base nodes out of `nodes`.
    pub fn with_stat_paths(self, stat_paths: BTreeSet<String>) -> Self {
        ShadowedReads { stat_paths, ..self }
    }
}
