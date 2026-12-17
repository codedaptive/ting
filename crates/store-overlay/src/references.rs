use crate::LayeredStore;
use graph_api::NodeReads;
use graph_api::ReferenceReads;
use graph_data::GraphError;
use shared_model::Node;
use shared_model::ReferenceKind;
use shared_model::UnresolvedReference;
use std::collections::HashMap;
use store_kit::StoreError;
use store_shadow::encode;
use reference_data::reference_name_tail;

/// Each read runs the pin check (`shadowed_reads`) and drops the base references the overlay hides (from a hidden
/// node, or with an overridden key). Row ids are layered (`encode`): a base row's id unchanged, an overlay
/// row's `(depth << 40) | rowid`, so ids ascend base rows first and `pending_references_after` pages across both. An
/// overlay copy of an overridden base row (`ShadowedReads::in_place`: the row a park, requeue or row-id write a single
/// index makes in place acts on) answers with that base row's id, at its position, and only there. The two failed-reference
/// reads delegate to `layered_failed_references_named` and `layered_failed_references_from_nodes`.
impl ReferenceReads for LayeredStore {
    fn references_from(&self, node_id: &str, kinds: &[ReferenceKind]) -> Result<Vec<UnresolvedReference>, GraphError> {
        let shadow = self.stack.shadowed_reads()?;
        let mut references: Vec<_> = self
            .stack
            .base
            .references_from(node_id, kinds)?
            .into_iter()
            .filter(|reference| !shadow.hides_reference(reference))
            .collect();
        references.extend(self.stack.overlay.references_from(node_id, kinds)?.into_iter().map(|mut reference| {
            reference.row_id = reference
                .row_id
                .map(|id| shadow.in_place.get(&id).copied().unwrap_or_else(|| encode(self.stack.depth, id)));
            reference
        }));
        // `Store::references_from` orders by (reference_name, id).
        references.sort_by(|a, b| (&a.reference_name, a.row_id).cmp(&(&b.reference_name, b.row_id)));
        Ok(references)
    }

    fn pending_references_after(
        &self,
        after: i64,
        limit: usize,
        prerequisites: Option<bool>,
    ) -> Result<Vec<UnresolvedReference>, GraphError> {
        let shadow = self.stack.shadowed_reads()?;
        let in_place = store_merge::pending_in_place(&self.stack, &shadow, prerequisites)?;
        Ok(self.layered_pending(
            &shadow,
            &in_place,
            after,
            limit,
            |after, limit| Ok(self.stack.base.pending_references_after(after, limit, prerequisites)?),
            |after, limit| self.stack.overlay.pending_references_after(after, limit, prerequisites),
        )?)
    }

    fn failed_references_named(&self, tails: &[&str]) -> Result<Vec<(UnresolvedReference, Node)>, GraphError> {
        Ok(self.layered_failed_references_named(tails)?)
    }

    fn failed_references_from_nodes(
        &self,
        ids: &[&str],
        kinds: &[ReferenceKind],
    ) -> Result<Vec<UnresolvedReference>, GraphError> {
        Ok(self.layered_failed_references_from_nodes(ids, kinds)?)
    }
}

impl LayeredStore {
    /// The stack's failed references named by `tails` (`layered_failed_references_by_tail_unpaired`: every layer's,
    /// less what the layers above it hide), each paired with its from-node as the merged view answers it (one
    /// `nodes_by_ids` on the stack), so a base node the overlay replaced answers as the overlay's row and a base
    /// reference whose from-node only the overlay holds is paired with that node; a reference whose from-node the
    /// merged view lacks is left out.
    /// Ordered as `Store::failed_references_named`: by the name tail `park_references` stored, then row id.
    pub(crate) fn layered_failed_references_named(
        &self,
        tails: &[&str],
    ) -> Result<Vec<(UnresolvedReference, Node)>, StoreError> {
        let references = self.layered_failed_references_by_tail_unpaired(tails)?;
        let from_ids: Vec<&str> = references.iter().map(|r| r.from_node_id.as_str()).collect();
        let nodes: HashMap<String, Node> =
            NodeReads::nodes_by_ids(self, &from_ids)?.into_iter().map(|node| (node.id.clone(), node)).collect();
        let mut pairs: Vec<(String, UnresolvedReference, Node)> = references
            .into_iter()
            .filter_map(|reference| {
                let node = nodes.get(&reference.from_node_id)?.clone();
                let tail = reference_name_tail(&reference.reference_name, Some(reference.reference_kind.as_str()));
                Some((tail, reference, node))
            })
            .collect();
        pairs.sort_by(|a, b| (&a.0, a.1.row_id).cmp(&(&b.0, b.1.row_id)));
        Ok(pairs.into_iter().map(|(_, reference, node)| (reference, node)).collect())
    }

    /// The stack's failed references with a full name in `names` (`layered_failed_references_by_full_name_unpaired`:
    /// every layer's, less what the layers above it hide), each paired with its from-node as the merged view answers
    /// it (one `nodes_by_ids` on the stack), so a base node the overlay replaced answers as the overlay's row and a
    /// base reference whose from-node only the overlay holds is paired with that node; a reference whose from-node
    /// the merged view lacks is left out.
    /// Ordered as `Store::failed_references_with_full_name`: by reference name, then row id.
    pub(crate) fn layered_failed_references_with_full_name(
        &self,
        names: &[&str],
    ) -> Result<Vec<(UnresolvedReference, Node)>, StoreError> {
        let references = self.layered_failed_references_by_full_name_unpaired(names)?;
        let from_ids: Vec<&str> = references.iter().map(|r| r.from_node_id.as_str()).collect();
        let nodes: HashMap<String, Node> =
            NodeReads::nodes_by_ids(self, &from_ids)?.into_iter().map(|node| (node.id.clone(), node)).collect();
        let mut pairs: Vec<(UnresolvedReference, Node)> = references
            .into_iter()
            .filter_map(|reference| {
                let node = nodes.get(&reference.from_node_id)?.clone();
                Some((reference, node))
            })
            .collect();
        pairs.sort_by(|a, b| (&a.0.reference_name, a.0.row_id).cmp(&(&b.0.reference_name, b.0.row_id)));
        Ok(pairs)
    }
}
