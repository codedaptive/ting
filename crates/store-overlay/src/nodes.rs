use crate::LayeredStore;
use shared::Node;
use shared::NodeKind;
use store_kit::StoreError;
use store_merge::merged_prefix_matches;
use store_merge::merged_substring_matches;
use store_row::CatalogNode;
use store_shadow::ShadowedReads;
use store_graph_adapter::native::CatalogReads;
use store_graph_adapter::native::NodeReads;
use store_types::NameSubstringMatch;
use store_types::NameSubstringOptions;

/// Each read runs the pin check (`shadowed_reads`), asks the base and the overlay, drops the base's hidden node rows
/// (`ShadowedReads::hides_node_row`: a content-shadowed path's nodes, and the base rows of ids the overlay holds, which a
/// single index's node write replaces) and orders the rest as the single `Store` method does, ties base rows first.
impl NodeReads for LayeredStore {
    fn node_by_id(&self, id: &str) -> Result<Option<Node>, StoreError> {
        let shadow = self.stack.shadowed_reads()?;
        if let Some(node) = self.stack.overlay.node_by_id(id)? {
            return Ok(Some(node));
        }
        if shadow.hides_node_row(id) {
            return Ok(None);
        }
        self.stack.base.node_by_id(id)
    }

    fn nodes_by_ids(&self, ids: &[&str]) -> Result<Vec<Node>, StoreError> {
        let shadow = self.stack.shadowed_reads()?;
        Ok(visible(&shadow, self.stack.base.nodes_by_ids(ids)?, self.stack.overlay.nodes_by_ids(ids)?))
    }

    fn nodes_by_file(&self, file_path: &str) -> Result<Vec<Node>, StoreError> {
        let shadow = self.stack.shadowed_reads()?;
        let base =
            if shadow.hides_content(file_path) { Vec::new() } else { self.stack.base.nodes_by_file(file_path)? };
        let mut nodes = visible(&shadow, base, self.stack.overlay.nodes_by_file(file_path)?);
        nodes.sort_by(|a, b| (a.start_line, &a.id).cmp(&(b.start_line, &b.id)));
        Ok(nodes)
    }

    fn nodes_by_name(&self, name: &str) -> Result<Vec<Node>, StoreError> {
        let shadow = self.stack.shadowed_reads()?;
        Ok(by_file_line_id(visible(
            &shadow,
            self.stack.base.nodes_by_name(name)?,
            self.stack.overlay.nodes_by_name(name)?,
        )))
    }

    fn nodes_by_qualified_name(&self, qualified_name: &str) -> Result<Vec<Node>, StoreError> {
        let shadow = self.stack.shadowed_reads()?;
        let base = self.stack.base.nodes_by_qualified_name(qualified_name)?;
        Ok(by_file_line_id(visible(&shadow, base, self.stack.overlay.nodes_by_qualified_name(qualified_name)?)))
    }

    fn nodes_by_lower_name(&self, name: &str) -> Result<Vec<Node>, StoreError> {
        let shadow = self.stack.shadowed_reads()?;
        let base = self.stack.base.nodes_by_lower_name(name)?;
        Ok(by_file_line_id(visible(&shadow, base, self.stack.overlay.nodes_by_lower_name(name)?)))
    }

    fn nodes_by_kind(&self, kind: NodeKind) -> Result<Vec<Node>, StoreError> {
        let shadow = self.stack.shadowed_reads()?;
        Ok(by_file_line_id(visible(
            &shadow,
            self.stack.base.nodes_by_kind(kind)?,
            self.stack.overlay.nodes_by_kind(kind)?,
        )))
    }

    fn nodes_by_name_prefix(&self, prefix: &str, limit: usize) -> Result<Vec<Node>, StoreError> {
        let shadow = self.stack.shadowed_reads()?;
        merged_prefix_matches(&shadow, &*self.stack.base, &self.stack.overlay, prefix, limit)
    }

    fn nodes_by_name_substring(
        &self,
        substring: &str,
        options: &NameSubstringOptions,
    ) -> Result<Vec<NameSubstringMatch>, StoreError> {
        let shadow = self.stack.shadowed_reads()?;
        merged_substring_matches(&shadow, &*self.stack.base, &self.stack.overlay, substring, options)
    }
}

/// The base's `base` nodes whose row `shadow` does not hide, then the overlay's `overlay` nodes.
fn visible(shadow: &ShadowedReads, base: Vec<Node>, overlay: Vec<Node>) -> Vec<Node> {
    let mut nodes: Vec<Node> = base.into_iter().filter(|node| !shadow.hides_node_row(&node.id)).collect();
    nodes.extend(overlay);
    nodes
}

/// The name, qualified-name, lower-name and kind reads' order: file path, start line, id (stable, so ties keep base
/// rows first).
fn by_file_line_id(mut nodes: Vec<Node>) -> Vec<Node> {
    nodes.sort_by(|a, b| (&a.file_path, a.start_line, &a.id).cmp(&(&b.file_path, b.start_line, &b.id)));
    nodes
}

/// The pin check (`shadowed_reads`), then one page of `merged_catalog_after`. Row ids ascend over the whole stack:
/// the base's rows keep their ids and this layer's own rows are `(depth << 40) | rowid` (`encode`), so a
/// caller pages with the last `row_id` as it pages one `Store`.
impl CatalogReads for LayeredStore {
    fn node_catalog_after(&self, after_row_id: i64, limit: usize) -> Result<Vec<CatalogNode>, StoreError> {
        let shadow = self.stack.shadowed_reads()?;
        store_merge::merged_catalog_after(&self.stack, &shadow, after_row_id, limit)
    }
}
