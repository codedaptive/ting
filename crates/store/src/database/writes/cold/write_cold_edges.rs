use std::collections::HashSet;
use persistence_kit::{SqliteShard, TypedValue};
use ::shared::Edge;
use super::COLD_SHARD_CHUNK;
use crate::database::base::store_error::StoreError;
use crate::row::{edge_to_columns, typed_value};
use crate::row::ABSENT_COORDINATE;

const EDGE_COLS: [&str; 10] = [
    "source",
    "target",
    "kind",
    "metadata",
    "line",
    "col",
    "provenance",
    "ref_name",
    "ref_name_tail",
    "ref_member_tail",
];

pub(in crate::database) fn write_cold_edges(
    shard: &SqliteShard,
    groups: &[&[Edge]],
) -> Result<Vec<(usize, usize)>, StoreError> {
    let cap = groups.iter().map(|group| group.len()).sum();
    let mut seen = HashSet::with_capacity(cap);
    let mut unique = Vec::with_capacity(cap);
    let mut counts = Vec::with_capacity(groups.len());
    for &group in groups {
        let before = unique.len();
        for edge in group {
            let line = edge.line.map_or(ABSENT_COORDINATE, i64::from);
            let col = edge.column.map_or(ABSENT_COORDINATE, i64::from);
            if seen.insert((
                edge.source.as_str(),
                edge.target.as_str(),
                edge.kind.as_str(),
                line,
                col,
            )) {
                unique.push((edge, line, col));
            }
        }
        let written = unique.len() - before;
        counts.push((written, group.len() - written));
    }
    unique.sort_unstable_by(|(a, al, ac), (b, bl, bc)| {
        a.source
            .cmp(&b.source)
            .then_with(|| a.target.cmp(&b.target))
            .then_with(|| a.kind.as_str().cmp(b.kind.as_str()))
            .then_with(|| al.cmp(bl))
            .then_with(|| ac.cmp(bc))
    });

    let mut chunk_rows: Vec<Vec<TypedValue>> = Vec::with_capacity(COLD_SHARD_CHUNK);
    for chunk in unique.chunks(COLD_SHARD_CHUNK) {
        chunk_rows.clear();
        for &(edge, _, _) in chunk {
            let cols = edge_to_columns(edge).map_err(StoreError::Row)?;
            chunk_rows.push(cols.into_iter().map(|(_, v)| typed_value(v)).collect());
        }
        shard
            .insert("edges", &EDGE_COLS, &chunk_rows)
            .map_err(StoreError::Kit)?;
    }
    Ok(counts)
}
