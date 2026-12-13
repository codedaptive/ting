use super::*;

#[cfg(unix)]
pub(crate) fn oracle_has_fts5() {
    // The oracle is the outside sqlite3 (`fts5_oracle_sqlite3`). This test checks only that it runs and has FTS5; no
    // version is pinned. The port-vs-FTS5 comparisons in this file and in search_rank_oracle.rs are the real test,
    // and every oracle assertion, guards included, names the oracle's version, so a failure after a SQLite upgrade
    // says which version it was.
    let table = OracleTable::new(&[
        row("function:00", "alpha", None),
        row("function:01", "beta", None),
    ]);
    let version = table.sqlite_version();
    let matched: Vec<i64> = table
        .bm25(&match_expr(&["alpha".to_string()]))
        .unwrap_or_else(|e| panic!("FTS5 (sqlite3 {version}) rejected the query: {e}"))
        .iter()
        .map(|r| r.0)
        .collect();
    assert_eq!(matched, [1], "rows matching \"alpha\"* (sqlite3 {version})");
}

#[cfg(unix)]
pub(crate) fn code_points_tokenize_as_fts5_does() {
    // About 330k code points, each tokenized at a token's start and in its middle; this sweep is what proves the
    // category and fold tables.
    // Planes 0-2, 14 and 15 in full: SQLite's tables hold runs there. Planes 3-13 and 16 are sampled every 0x101:
    // the tables give them no runs (category 0, no fold), so every code point there takes the same path.
    let code_points: Vec<char> = (1..0x30000)
        .chain(0xE0000..0x100000)
        .chain((0x30000..0xE0000).step_by(0x101))
        .chain((0x100000..0x110000).step_by(0x101))
        .filter_map(char::from_u32)
        .collect();
    let rows: Vec<OracleRow> = code_points
        .chunks(256)
        .enumerate()
        .map(|(i, chunk)| {
            let text: String = chunk.iter().map(|c| format!("{c}q q{c}q ")).collect();
            [
                Some(format!("file:{i}")),
                Some(text),
                Some(String::new()),
                None,
                None,
            ]
        })
        .collect();
    assert_token_streams_match(&rows, &OracleTable::new(&rows));
}

#[cfg(unix)]
pub(crate) fn random_corpus_token_streams_match_fts5() {
    let rows = random_rows(0x5EED_F75, 400);
    assert_token_streams_match(&rows, &OracleTable::new(&rows));
}
