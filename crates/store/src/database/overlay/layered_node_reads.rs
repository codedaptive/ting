//! `NodeReads for LayeredStore`: the node lookups over a stack.

use ::shared::{Node, NodeKind};

use super::layered_store::LayeredStore;
use super::merged_prefix_matches::merged_prefix_matches;
use super::merged_substring_matches::merged_substring_matches;
use super::shadowed_reads::ShadowedReads;
use crate::database::base::store_error::StoreError;
use crate::database::explore::{NameSubstringMatch, NameSubstringOptions};
use crate::database::layered::NodeReads;

/// Each read runs the pin check (`shadowed_reads`), asks the base and the overlay, drops the base's hidden node rows
/// (`ShadowedReads::hides_node_row`: a content-shadowed path's nodes, and the base rows of ids the overlay holds, which a
/// single index's node write replaces) and orders the rest as the single `Store` method does, ties base rows first.
impl NodeReads for LayeredStore {
    fn node_by_id(&self, id: &str) -> Result<Option<Node>, StoreError> {
        let shadow = self.shadowed_reads()?;
        if let Some(node) = self.overlay.node_by_id(id)? {
            return Ok(Some(node));
        }
        if shadow.hides_node_row(id) {
            return Ok(None);
        }
        self.base.node_by_id(id)
    }

    fn nodes_by_ids(&self, ids: &[&str]) -> Result<Vec<Node>, StoreError> {
        let shadow = self.shadowed_reads()?;
        Ok(visible(&shadow, self.base.nodes_by_ids(ids)?, self.overlay.nodes_by_ids(ids)?))
    }

    fn nodes_by_file(&self, file_path: &str) -> Result<Vec<Node>, StoreError> {
        let shadow = self.shadowed_reads()?;
        let base = if shadow.hides_content(file_path) { Vec::new() } else { self.base.nodes_by_file(file_path)? };
        let mut nodes = visible(&shadow, base, self.overlay.nodes_by_file(file_path)?);
        nodes.sort_by(|a, b| (a.start_line, &a.id).cmp(&(b.start_line, &b.id)));
        Ok(nodes)
    }

    fn nodes_by_name(&self, name: &str) -> Result<Vec<Node>, StoreError> {
        let shadow = self.shadowed_reads()?;
        Ok(by_file_line_id(visible(&shadow, self.base.nodes_by_name(name)?, self.overlay.nodes_by_name(name)?)))
    }

    fn nodes_by_qualified_name(&self, qualified_name: &str) -> Result<Vec<Node>, StoreError> {
        let shadow = self.shadowed_reads()?;
        let base = self.base.nodes_by_qualified_name(qualified_name)?;
        Ok(by_file_line_id(visible(&shadow, base, self.overlay.nodes_by_qualified_name(qualified_name)?)))
    }

    fn nodes_by_lower_name(&self, name: &str) -> Result<Vec<Node>, StoreError> {
        let shadow = self.shadowed_reads()?;
        let base = self.base.nodes_by_lower_name(name)?;
        Ok(by_file_line_id(visible(&shadow, base, self.overlay.nodes_by_lower_name(name)?)))
    }

    fn nodes_by_kind(&self, kind: NodeKind) -> Result<Vec<Node>, StoreError> {
        let shadow = self.shadowed_reads()?;
        Ok(by_file_line_id(visible(&shadow, self.base.nodes_by_kind(kind)?, self.overlay.nodes_by_kind(kind)?)))
    }

    fn nodes_by_name_prefix(&self, prefix: &str, limit: usize) -> Result<Vec<Node>, StoreError> {
        let shadow = self.shadowed_reads()?;
        merged_prefix_matches(&shadow, &*self.base, &self.overlay, prefix, limit)
    }

    fn nodes_by_name_substring(
        &self,
        substring: &str,
        options: &NameSubstringOptions,
    ) -> Result<Vec<NameSubstringMatch>, StoreError> {
        let shadow = self.shadowed_reads()?;
        merged_substring_matches(&shadow, &*self.base, &self.overlay, substring, options)
    }
}

pub(super) fn visible(shadow: &ShadowedReads, base: Vec<Node>, overlay: Vec<Node>) -> Vec<Node> {
    let mut nodes: Vec<Node> = base.into_iter().filter(|node| !shadow.hides_node_row(&node.id)).collect();
    nodes.extend(overlay);
    nodes
}

pub(super) fn by_file_line_id(mut nodes: Vec<Node>) -> Vec<Node> {
    nodes.sort_by(|a, b| (&a.file_path, a.start_line, &a.id).cmp(&(&b.file_path, b.start_line, &b.id)));
    nodes
}
