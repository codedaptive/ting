//! `Fts5PhraseInRow`: what FTS5's bm25() knows about one query phrase while it scores one row.

/// One phrase of the query (the fork's `"term"*`), seen from the row being scored.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fts5PhraseInRow {
    /// Rows of the whole table holding at least one instance of the phrase (FTS5's `nHit`, from `xQueryPhrase`).
    pub rows_matching: i64,
    /// Instances of the phrase in this row, per column in the table's column order (`phrase_column_instances`).
    /// Zero everywhere when the row matched through other phrases only.
    pub column_instances: Vec<u32>,
}
