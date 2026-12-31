use ::shared::Node;

use super::overlay_base::OverlayBase;
use super::shadowed_reads::ShadowedReads;
use crate::database::base::store_error::StoreError;

pub(super) fn replaced_of(base: &dyn OverlayBase, shadow: &ShadowedReads, ids: &[&str]) -> Result<Vec<Node>, StoreError> {
    let mut nodes = base.nodes_by_ids(ids)?;
    nodes.retain(|node| !shadow.hides_content(&node.file_path) && !shadow.node_ids.contains(&node.id));
    Ok(nodes)
}
