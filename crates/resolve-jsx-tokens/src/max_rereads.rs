//! The bound on rereads (4fdda779 jsx-code.ts:55-56).

/// How many elements may fail to read before the file is read as it is.
pub const MAX_REREADS: u32 = 64;
