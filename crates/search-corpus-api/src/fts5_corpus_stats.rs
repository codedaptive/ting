//! `Fts5CorpusStats`: the table-wide numbers FTS5's bm25() reads once per query.

/// The whole search table, every node a row (file and import nodes included: FTS5 counts every row, and the fork
/// filters kinds after MATCH). FTS5 averages the row length over all columns together, so it needs no per-column
/// totals.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fts5CorpusStats {
    /// Number of rows, FTS5's `xRowCount`. Greater than 0 whenever a query matched anything.
    pub rows: i64,
    /// Tokens in all columns of all rows, FTS5's `xColumnTotalSize(-1)`.
    pub tokens: i64,
}
