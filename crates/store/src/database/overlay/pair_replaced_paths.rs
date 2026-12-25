use std::collections::{BTreeSet, HashSet};

use persistence_kit::RowStore;

use ::shared::pair_reindexed_nodes;

use super::overlay_base::OverlayBase;
use super::put_node_pairs::put_node_pairs;
use super::shadowed_reads::ShadowedReads;
use crate::database::query::ascending::ascending;
use crate::database::query::query_mapped::query_mapped;
use crate::database::query::text_eq::text_eq;
use crate::database::writes::store_batch::StoreBatch;
use crate::row::node_from_row;
use crate::{NodePair, StoreError};

pub(in crate::database) fn pair_replaced_paths(
    rows: &dyn RowStore,
    base: &dyn OverlayBase,
    shadow: &ShadowedReads,
    paths: &[&str],
    batch: &StoreBatch,
) -> Result<(), StoreError> {
    let mut replaced: BTreeSet<&str> = paths.iter().copied().collect();
    replaced.extend(batch.files.iter().map(|file| file.path.as_str()));
    replaced.extend(batch.nodes.iter().map(|node| node.file_path.as_str()));
    replaced.retain(|path| shadow.hides_content(path));
    for path in replaced {
        let below = base.nodes_by_file(path)?;
        if below.is_empty() {
            continue;
        }
        let order = ascending("nodes", &["start_line", "id"]);
        let layer = query_mapped(rows, "nodes", Some(&text_eq("nodes", "file_path", path)), &order, None, node_from_row)?;
        let pairs: Vec<NodePair> = pair_reindexed_nodes(&below, &layer)
            .into_iter()
            .map(|(base_node_id, layer_node_id)| NodePair { base_node_id, layer_node_id })
            .collect();
        let below: HashSet<String> = below.into_iter().map(|node| node.id).collect();
        let layer: HashSet<String> = layer.into_iter().map(|node| node.id).collect();
        put_node_pairs(rows, base, &below, &layer, &pairs, &|id| shadow.hides_node(id))?;
    }
    Ok(())
}
