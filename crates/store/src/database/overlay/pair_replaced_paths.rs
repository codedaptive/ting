use std::collections::HashSet;

use persistence_kit::RowStore;

use ::shared::{pair_reindexed_nodes, Node};

use super::overlay_base::OverlayBase;
use super::override_rows::OverrideRows;
use super::put_node_pairs::put_node_pairs;
use super::shadowed_reads::ShadowedReads;
use crate::database::writes::store_batch::StoreBatch;
use crate::layer_file::OverrideCause;
use crate::{EdgeKey, NodePair, StoreError};

pub(in crate::database) fn pair_replaced_paths(
    rows: &dyn RowStore,
    base: &dyn OverlayBase,
    shadow: &ShadowedReads,
    paths: &[&str],
    batch: &StoreBatch,
) -> Result<(), StoreError> {
    let (mut unpaired, mut settled) = (Vec::new(), Vec::new());
    for &path in paths {
        let below = base.nodes_by_file(path)?;
        let next: Vec<Node> = batch.nodes.iter().filter(|node| node.file_path == path).cloned().collect();
        let map = pair_reindexed_nodes(&below, &next);
        let below_ids: HashSet<String> = below.into_iter().map(|node| node.id).collect();
        let next_ids: HashSet<String> = next.into_iter().map(|node| node.id).collect();
        let (kept, lost): (Vec<String>, Vec<String>) =
            below_ids.iter().cloned().partition(|id| map.contains_key(id) || next_ids.contains(id));
        let pairs: Vec<NodePair> = map
            .into_iter()
            .map(|(base_node_id, layer_node_id)| NodePair { base_node_id, layer_node_id })
            .collect();
        put_node_pairs(rows, &below_ids, &next_ids, &pairs)?;
        settled.extend(kept.into_iter().map(OverrideCause::UnpairedNode));
        unpaired.extend(lost);
    }
    OverrideRows::drop_causes(rows, &settled)?;
    let unpaired: Vec<&str> = unpaired.iter().map(String::as_str).collect();
    for edge in base.edges_into(&unpaired, &[])? {
        if !shadow.hides_node(&edge.source) {
            OverrideRows::edge(&EdgeKey::from(&edge)).hide_for(rows, &OverrideCause::UnpairedNode(edge.target.clone()))?;
        }
    }
    Ok(())
}
