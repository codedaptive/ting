//! A call scanned from its `(` (fork 4fdda779 src/resolution/frameworks/express.ts:371-419).

/// A call scanned from its `(`: the byte offset of its matching `)`, and `safe[open..=close]` with every byte of a
/// string's contents and a regex literal's body replaced by a space (a `\n` kept), so offsets into it are offsets
/// into `safe`.
pub(crate) struct ScannedCall {
    pub(crate) close: usize,
    pub(crate) structure: String,
}
