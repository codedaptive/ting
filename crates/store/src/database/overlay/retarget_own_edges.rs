use std::collections::HashMap;

use persistence_kit::RowStore;

use super::layered_store::LayeredStore;
use super::shadowed_reads::ShadowedReads;
use super::visible_base_edge_keys::visible_base_edge_keys;
use crate::database::query::edge_key_matches::edge_key_matches;
use crate::database::query::query_mapped::query_mapped;
use crate::database::writes::batch_report::BatchReport;
use crate::database::writes::delete_edge_rows_by_key::delete_edge_rows_by_key;
use crate::database::writes::insert_edges::insert_edges;
use crate::row::edge_from_row;
use crate::{EdgeKey, StoreError};

pub(super) fn retarget_own_edges(
    layer: &LayeredStore,
    shadow: &ShadowedReads,
    moves: &[(EdgeKey, EdgeKey)],
) -> Result<u64, StoreError> {
    let visible = visible_base_edge_keys(&*layer.base, shadow, moves.iter().map(|(_, to)| to.source.as_str()))?;
    layer.layer_transaction(|rows| move_edges(rows, &visible, moves))
}

fn move_edges(
    rows: &dyn RowStore,
    visible: &HashMap<EdgeKey, EdgeKey>,
    moves: &[(EdgeKey, EdgeKey)],
) -> Result<u64, StoreError> {
    let mut moved = 0;
    let mut report = BatchReport::default();
    for (from, to) in moves {
        if from == to {
            continue;
        }
        let predicate = edge_key_matches(from);
        let Some(mut edge) = query_mapped(rows, "edges", Some(&predicate), &[], None, edge_from_row)?.pop() else {
            continue;
        };
        delete_edge_rows_by_key(rows, std::slice::from_ref(from))?;
        moved += 1;
        if visible.contains_key(to) {
            continue;
        }
        edge.source.clone_from(&to.source);
        edge.target.clone_from(&to.target);
        edge.kind = to.kind;
        edge.line = to.line;
        edge.column = to.col;
        insert_edges(rows, &[edge], &mut report)?;
    }
    Ok(moved)
}
