//! `decode_meta`: the meta table (row counts, the errors JSON) checked and read.

use super::read_u32::read_u32;
use super::table_meta::TableMeta;
use ::kernel::buffers::KERNEL_ABI_VERSION;
use ::kernel::buffers::META_SIZE;
use ::kernel::buffers::NONE;
use ::shared::ExtractionError;
use extract_base_control::KernelError;

// Byte offsets in the meta table (`kernel/src/buffers.rs`, the fork's `META` in `layout.ts`). The arena length (16)
// and the kernel-side duration (28) are not read: the fork's decode does not read them either.
const VERSION: usize = 0;
const NODE_COUNT: usize = 4;
const EDGE_COUNT: usize = 8;
const REF_COUNT: usize = 12;
const ERRORS_OFF: usize = 20;
const ERRORS_LEN: usize = 24;

/// The meta table read: a table shorter than `META_SIZE` or written for another ABI version is a decode error, as
/// in the fork's `decodeExtractBuffers`; the errors JSON, when present, is parsed into `ExtractionError`s.
pub(crate) fn decode_meta(meta: &[u8], arena: &[u8]) -> Result<TableMeta, KernelError> {
    if meta.len() < META_SIZE {
        return Err(KernelError::Decode(format!("kernel meta too short: {}", meta.len())));
    }
    let version = meta[VERSION];
    if version != KERNEL_ABI_VERSION {
        return Err(KernelError::Decode(format!(
            "kernel buffer ABI {version} != expected {KERNEL_ABI_VERSION}"
        )));
    }
    let mut errors = Vec::new();
    let errors_off = read_u32(meta, ERRORS_OFF);
    if errors_off != NONE {
        let start = errors_off as usize;
        let end = start + read_u32(meta, ERRORS_LEN) as usize;
        let json = arena
            .get(start..end)
            .ok_or_else(|| KernelError::Decode(format!("errors JSON {start}..{end} past the arena")))?;
        errors =
            serde_json::from_slice::<Vec<ExtractionError>>(json).map_err(|e| KernelError::Decode(format!("errors JSON: {e}")))?;
    }
    Ok(TableMeta {
        node_count: read_u32(meta, NODE_COUNT) as usize,
        edge_count: read_u32(meta, EDGE_COUNT) as usize,
        ref_count: read_u32(meta, REF_COUNT) as usize,
        errors,
    })
}
