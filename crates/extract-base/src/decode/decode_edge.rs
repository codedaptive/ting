//! `decode_edge`: one edge row into an `Edge` (the edge loop of the fork's `decodeExtractBuffers`).

use super::arena_str::arena_str;
use super::endpoint_id::endpoint_id;
use super::read_u32::read_u32;
use ::kernel::buffers::NONE;
use ::shared_model::Edge;
use ::shared_model::EdgeKind;
use ::shared_model::Provenance;
use crate::control::KernelError;

// Byte offsets in an edge row (`kernel/src/buffers.rs`, the fork's `EDGE` in `layout.ts`).
const SOURCE_IDX: usize = 0;
const TARGET_IDX: usize = 4;
const KIND: usize = 8;
const PROVENANCE: usize = 9;
const LINE: usize = 12;
const COLUMN: usize = 16;
const METADATA_JSON: usize = 20;
const SOURCE_ID_STR: usize = 28;
const TARGET_ID_STR: usize = 36;

/// The provenance byte's values (the fork's `PROVENANCES`); 0 and anything past the table mean absent.
const PROVENANCES: [Option<Provenance>; 4] = [
    None,
    Some(Provenance::TreeSitter),
    Some(Provenance::Scip),
    Some(Provenance::Heuristic),
];

/// The edge in `row`, its endpoints resolved through `ids` (node row index to node id). Line and column are absent
/// when the row holds `NONE`; metadata is the row's JSON object. A kind past the edge-kind table or metadata that is
/// not a JSON object is a decode error.
pub(crate) fn decode_edge(row: &[u8], arena: &[u8], ids: &[String]) -> Result<Edge, KernelError> {
    let kind_byte = row[KIND];
    let kind = *EdgeKind::ALL
        .get(kind_byte as usize)
        .ok_or_else(|| KernelError::Decode(format!("edge kind {kind_byte} past the edge-kind table")))?;
    let metadata = match arena_str(arena, row, METADATA_JSON)? {
        Some(json) => Some(
            serde_json::from_str::<serde_json::Map<String, serde_json::Value>>(&json)
                .map_err(|e| KernelError::Decode(format!("edge metadata JSON: {e}")))?,
        ),
        None => None,
    };
    let optional = |at: usize| Some(read_u32(row, at)).filter(|v| *v != NONE);
    Ok(Edge {
        source: endpoint_id(read_u32(row, SOURCE_IDX), arena, row, SOURCE_ID_STR, ids)?,
        target: endpoint_id(read_u32(row, TARGET_IDX), arena, row, TARGET_ID_STR, ids)?,
        kind,
        metadata,
        line: optional(LINE),
        column: optional(COLUMN),
        provenance: PROVENANCES.get(row[PROVENANCE] as usize).copied().flatten(),
    })
}
