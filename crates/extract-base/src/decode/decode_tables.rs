//! `decode_tables`: one file's five kernel tables into an `ExtractionResult` (the fork's `decodeExtractBuffers`).

use std::time::{SystemTime, UNIX_EPOCH};

use super::decode_edge::decode_edge;
use super::decode_meta::decode_meta;
use super::decode_node::decode_node;
use super::decode_ref::decode_ref;
use ::kernel::buffers::EmitOut;
use ::kernel::buffers::EDGE_ROW_SIZE;
use ::kernel::buffers::NODE_ROW_SIZE;
use ::kernel::buffers::REF_ROW_SIZE;
use ::shared_model::ExtractionResult;
use ::shared_model::Language;
use crate::control::KernelError;

/// The tables in `out`, decoded in row order: nodes first (their ids resolve the edge and ref endpoints given by
/// row index), then edges, references and the errors JSON. Every node gets `file_path`, `language` and one shared
/// `updated_at` (now, in milliseconds since the epoch). `duration_ms` is left 0, as in the fork, for the caller to
/// set. A table shorter than its row count says is a decode error.
pub fn decode_tables(out: &EmitOut, file_path: &str, language: Language) -> Result<ExtractionResult, KernelError> {
    let meta = decode_meta(&out.meta, &out.arena)?;
    let node_rows = rows(&out.nodes, meta.node_count, NODE_ROW_SIZE, "nodes")?;
    let edge_rows = rows(&out.edges, meta.edge_count, EDGE_ROW_SIZE, "edges")?;
    let ref_rows = rows(&out.refs, meta.ref_count, REF_ROW_SIZE, "refs")?;
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0);

    let nodes = node_rows
        .map(|row| decode_node(row, &out.arena, file_path, language, now))
        .collect::<Result<Vec<_>, _>>()?;
    let ids: Vec<String> = nodes.iter().map(|n| n.id.clone()).collect();
    let edges = edge_rows
        .map(|row| decode_edge(row, &out.arena, &ids))
        .collect::<Result<Vec<_>, _>>()?;
    let unresolved_references = ref_rows
        .map(|row| decode_ref(row, &out.arena, &ids, file_path))
        .collect::<Result<Vec<_>, _>>()?;

    Ok(ExtractionResult {
        nodes,
        edges,
        unresolved_references,
        errors: meta.errors,
        duration_ms: 0.0,
        ..Default::default()
    })
}

/// The first `count` rows of `table`, each `size` bytes, or a decode error when the table is shorter.
fn rows<'a>(table: &'a [u8], count: usize, size: usize, name: &str) -> Result<std::slice::ChunksExact<'a, u8>, KernelError> {
    let len = count * size;
    let used = table
        .get(..len)
        .ok_or_else(|| KernelError::Decode(format!("{name} table holds {} bytes, {count} rows need {len}", table.len())))?;
    Ok(used.chunks_exact(size))
}
