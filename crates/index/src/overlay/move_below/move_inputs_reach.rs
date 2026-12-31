use super::{move_reach::MoveReach, move_reaches_layer::move_reaches_layer, MoveInputs, MovedPathClasses};
use std::collections::BTreeSet;
use store::layer_file::{EdgeOverride, ReferenceOverride};
use store::EdgeKey;

impl MoveInputs<'_> {
    pub(super) fn reaches_layer(
        &self,
        moved: &BTreeSet<String>,
        classes: &MovedPathClasses,
        hidden: &[EdgeKey],
        edges: &[EdgeOverride],
        references: &[ReferenceOverride],
    ) -> bool {
        let targets = self.held_edges.iter().map(|edge| &edge.edge.target);
        let ends = hidden.iter().flat_map(|key| [&key.source, &key.target]);
        let sources = edges.iter().map(|edge| &edge.hidden.source)
            .chain(references.iter().map(|r| &r.hidden.from_node_id));
        move_reaches_layer(&MoveReach {
            moved: moved.clone(),
            layer_holds_a_moved_path: classes.inherited.len() != moved.len(),
            held_key_node_files: targets.chain(ends).map(|id| (self.node_file)(id)).collect(),
            override_source_files: sources.map(|id| (self.node_file)(id)).collect(),
            moved_references_in_reach: !self.moved_reference_names.is_disjoint(&self.reach.target_names)
                || !self.moved_parked_keys.is_disjoint(&self.reach.parked_keys)
                || !self.reach.unknown.is_disjoint(self.config_languages_moved),
            delta_names: self.delta_below.clone(),
            layer_reference_names: self.layer_reference_names.clone(),
            reach_names: self.reach.target_names.clone(),
            config_languages_moved: self.config_languages_moved.clone(),
            reference_languages: self.reference_languages.clone(),
        })
    }
}
