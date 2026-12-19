use std::collections::{HashMap, HashSet};
use persistence_kit::{SqliteShard, TypedValue};
use ::shared::Node;
use super::COLD_SHARD_CHUNK;
use crate::database::base::store_error::StoreError;
use crate::row::{node_to_columns, typed_value};
use crate::database::segment_vocab::is_segmentable_kind::is_segmentable_kind;

const NODE_COLS: [&str; 23] = [
    "id",
    "kind",
    "name",
    "qualified_name",
    "file_path",
    "language",
    "start_line",
    "end_line",
    "start_column",
    "end_column",
    "docstring",
    "signature",
    "visibility",
    "is_exported",
    "is_async",
    "is_static",
    "is_abstract",
    "decorators",
    "type_parameters",
    "return_type",
    "updated_at",
    "name_lower",
    "row_id",
];

pub(in crate::database) fn write_cold_nodes(
    shard: &SqliteShard,
    nodes: &[Node],
    mut first_row_id: i64,
) -> Result<(usize, usize), StoreError> {
    let mut last = HashMap::with_capacity(nodes.len());
    for node in nodes {
        last.insert(node.id.as_str(), node);
    }
    let mut kept: Vec<_> = last.into_values().filter(|node| {
        !node.id.is_empty() && !node.name.is_empty() && !node.file_path.is_empty()
    }).collect();
    kept.sort_unstable_by(|a, b| a.id.cmp(&b.id));

    let mut vocab: HashSet<(String, &str)> = HashSet::with_capacity(kept.len() * 2);
    let mut chunk_rows: Vec<Vec<TypedValue>> = Vec::with_capacity(COLD_SHARD_CHUNK);
    for chunk in kept.chunks(COLD_SHARD_CHUNK) {
        chunk_rows.clear();
        for node in chunk {
            let cols = node_to_columns(node).map_err(StoreError::Row)?;
            let mut row: Vec<TypedValue> = Vec::with_capacity(NODE_COLS.len());
            for (_, v) in cols {
                row.push(typed_value(v));
            }
            row.push(TypedValue::Text(node.name.to_ascii_lowercase()));
            row.push(TypedValue::Int(first_row_id));
            first_row_id += 1;
            chunk_rows.push(row);

            if is_segmentable_kind(node.kind) {
                for segment in name_segments::split_identifier_segments(&node.name) {
                    vocab.insert((segment, node.name.as_str()));
                }
            }
        }
        shard
            .insert("nodes", &NODE_COLS, &chunk_rows)
            .map_err(StoreError::Kit)?;
    }

    let mut vocab_sorted: Vec<(String, &str)> = vocab.into_iter().collect();
    vocab_sorted.sort_unstable();
    for chunk in vocab_sorted.chunks(COLD_SHARD_CHUNK) {
        chunk_rows.clear();
        for (segment, name) in chunk {
            chunk_rows.push(vec![
                TypedValue::Text(segment.clone()),
                TypedValue::Text((*name).to_string()),
            ]);
        }
        shard
            .insert("name_segment_vocab", &["segment", "name"], &chunk_rows)
            .map_err(StoreError::Kit)?;
    }
    Ok((kept.len(), nodes.len() - kept.len()))
}
