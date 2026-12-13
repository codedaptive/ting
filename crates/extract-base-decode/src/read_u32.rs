//! `read_u32`: one little-endian u32 from a kernel table row.

/// The u32 at `at`. Callers pass rows already sliced to their full width (`decode_tables` checks each table's
/// length against its row count), so `at + 4` is always in bounds.
pub(crate) fn read_u32(row: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([row[at], row[at + 1], row[at + 2], row[at + 3]])
}
