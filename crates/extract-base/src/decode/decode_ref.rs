//! `decode_ref`: one ref row into an `UnresolvedReference` (the ref loop of the fork's `decodeExtractBuffers`).

use super::arena_list::arena_list;
use super::arena_str::arena_str;
use super::endpoint_id::endpoint_id;
use super::read_u32::read_u32;
use ::kernel::buffers::FUNCTION_REF_CODE;
use ::kernel::buffers::REF_FLAG_FILE_PATH;
use ::shared_model::EdgeKind;
use ::shared_model::ReferenceKind;
use ::shared_model::UnresolvedReference;
use crate::control::KernelError;

// Byte offsets in a ref row (`kernel/src/buffers.rs`, the fork's `REF` in `layout.ts`).
const FROM_IDX: usize = 0;
const KIND: usize = 4;
const FLAGS: usize = 5;
const LINE: usize = 8;
const COLUMN: usize = 12;
const REFERENCE_NAME: usize = 16;
const CANDIDATES: usize = 24;
const FROM_ID_STR: usize = 32;

/// The reference in `row`, its source node resolved through `ids`. Only a row carrying `REF_FLAG_FILE_PATH` gets a
/// file path (`file_path`, the decoded file's own); no reference gets a language. That is the fork's decode: its
/// extractors emit ordinary references without either field, and its store fills the file path. A kind that is
/// neither an edge kind nor `FUNCTION_REF_CODE`, or an absent reference name, is a decode error.
pub(crate) fn decode_ref(row: &[u8], arena: &[u8], ids: &[String], file_path: &str) -> Result<UnresolvedReference, KernelError> {
    let kind_byte = row[KIND];
    let reference_kind = if kind_byte == FUNCTION_REF_CODE {
        ReferenceKind::FunctionRef
    } else {
        let kind = EdgeKind::ALL
            .get(kind_byte as usize)
            .ok_or_else(|| KernelError::Decode(format!("reference kind {kind_byte} is not a reference kind")))?;
        ReferenceKind::Edge(*kind)
    };
    let reference_name = arena_str(arena, row, REFERENCE_NAME)?
        .ok_or_else(|| KernelError::Decode("ref row without its reference name".to_string()))?;
    Ok(UnresolvedReference {
        from_node_id: endpoint_id(read_u32(row, FROM_IDX), arena, row, FROM_ID_STR, ids)?,
        reference_name,
        reference_kind,
        line: read_u32(row, LINE),
        column: read_u32(row, COLUMN),
        file_path: (row[FLAGS] & REF_FLAG_FILE_PATH != 0).then(|| file_path.to_string()),
        language: None,
        candidates: arena_list(arena, row, CANDIDATES)?,
        row_id: None,
        ..Default::default()
    })
}
