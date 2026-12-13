//! `tri_flag`: a tri-state boolean from the node row's flag bits (the fork's `flag` in `decode.ts`).

/// The boolean in bit pair `pair` (bit `2 * pair` says present, bit `2 * pair + 1` holds the value), or `None` when
/// the walker did not set it.
pub(crate) fn tri_flag(flags: u16, pair: u16) -> Option<bool> {
    if flags & (1 << (pair * 2)) == 0 {
        return None;
    }
    Some(flags & (1 << (pair * 2 + 1)) != 0)
}
