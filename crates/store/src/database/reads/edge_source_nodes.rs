use std::collections::HashMap;

use persistence_kit::RowStore;

use ::shared::{Edge, Language};
use super::projected_source_nodes::projected_source_nodes;
use crate::database::base::store_error::StoreError;
use crate::database::query::text_in_chunks::text_in_chunks;

pub(in crate::database) fn edge_source_nodes(
    rows: &dyn RowStore,
    edges: &[(i64, Edge)],
) -> Result<HashMap<String, (String, Language)>, StoreError> {
    let ids: Vec<&str> = edges.iter().map(|(_, edge)| edge.source.as_str()).collect();
    projected_source_nodes(rows, text_in_chunks("nodes", "id", &ids))
}
