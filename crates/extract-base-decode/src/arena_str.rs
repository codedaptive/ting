//! `arena_str`: an (offset, len) string field read from the arena (the fork's `str` in `decode.ts`).

use super::read_u32::read_u32;
use ::kernel::buffers::NONE;
use extract_base_control::KernelError;

/// The string the (offset, len) pair at `at` in `row` names, or `None` when the offset is `NONE` (field absent).
/// Invalid UTF-8 is replaced with U+FFFD, as Node's `Buffer.toString('utf8')` does; a slice past the arena's end is
/// a decode error.
pub(crate) fn arena_str(arena: &[u8], row: &[u8], at: usize) -> Result<Option<String>, KernelError> {
    let offset = read_u32(row, at);
    if offset == NONE {
        return Ok(None);
    }
    let len = read_u32(row, at + 4);
    let start = offset as usize;
    let end = start + len as usize;
    let bytes = arena
        .get(start..end)
        .ok_or_else(|| KernelError::Decode(format!("arena slice {start}..{end} past the arena's {} bytes", arena.len())))?;
    Ok(Some(String::from_utf8_lossy(bytes).into_owned()))
}
