//! `arena_list`: a NUL-joined list field read from the arena (the fork's `strList` in `decode.ts`).

use super::arena_str::arena_str;
use extract_base_control::KernelError;

/// The list the string field at `at` holds, split on NUL, or `None` when the field is absent. A present empty
/// string is one empty item, as JavaScript's `''.split('\0')` gives.
pub(crate) fn arena_list(arena: &[u8], row: &[u8], at: usize) -> Result<Option<Vec<String>>, KernelError> {
    Ok(arena_str(arena, row, at)?.map(|joined| joined.split('\0').map(str::to_string).collect()))
}
