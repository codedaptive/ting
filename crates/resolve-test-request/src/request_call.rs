//! `RequestCall`: one request call a test file's text shows (fork 4fdda779, tier-synthesizer.ts:1126-1138's `add`
//! arguments).

/// A request call found by a pattern, before its path is read.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct RequestCall {
    /// Byte index where the match starts: the line and column of the edge.
    pub(crate) index: usize,
    /// Byte index just past the call's `(` (or the `,` after `HttpMethod.X`), where the path argument starts.
    pub(crate) arg_at: usize,
    /// The verb as matched (`get`, `POST`); the site upper-cases it.
    pub(crate) method: String,
    /// The call as written, for the edge's `callee`.
    pub(crate) callee: String,
}
