use persistence_kit::RowStore;

use crate::database::query::query_mapped::query_mapped;
use crate::database::query::text_in_chunks::text_in_chunks;
use crate::row::read::text;
use crate::{NodePair, StoreError};

pub(super) fn node_pairs_in(rows: &dyn RowStore, column: &str, ids: &[&str]) -> Result<Vec<NodePair>, StoreError> {
    let mut pairs = Vec::new();
    for predicate in text_in_chunks("layer_node_pairs", column, ids) {
        pairs.extend(query_mapped(rows, "layer_node_pairs", Some(&predicate), &[], None, |row| {
            Ok(NodePair { layer_node_id: text(row, "layer_node_id")?, base_node_id: text(row, "base_node_id")? })
        })?);
    }
    Ok(pairs)
}
