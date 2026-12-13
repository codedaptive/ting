//! `fts5_idf`: the inverse document frequency FTS5's bm25() gives a phrase (fts5Bm25GetData in fts5_aux.c).

/// `ln((rows - rows_matching + 0.5) / (rows_matching + 0.5))`, or 1e-6 when that is not positive (a phrase in at
/// least half the rows), as SQLite clamps it so a common phrase still adds a little.
pub fn fts5_idf(rows: i64, rows_matching: i64) -> f64 {
    let idf = ((rows - rows_matching) as f64 + 0.5) / (rows_matching as f64 + 0.5);
    let idf = idf.ln();
    if idf <= 0.0 {
        1e-6
    } else {
        idf
    }
}
