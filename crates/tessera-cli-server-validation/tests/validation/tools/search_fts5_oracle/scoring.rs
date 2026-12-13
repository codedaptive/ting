use super::*;

#[cfg(unix)]
pub(crate) fn random_queries_match_the_same_rows_with_the_same_bm25() {
    let rows = random_rows(0x5EED_F75, 400);
    let table = OracleTable::new(&rows);
    let version = table.sqlite_version();
    let tokens: Vec<_> = rows.iter().map(port_tokens).collect();
    let queries: Vec<String> = FIXED_QUERIES
        .iter()
        .map(|q| q.to_string())
        .chain(random_queries(0xB25, &rows, 200))
        .collect();
    let mut compared = 0;
    let mut matched_rows = 0;
    for query in &queries {
        let terms = fts_phrases(query);
        if terms.is_empty() {
            // The fork runs no FTS query for these (searchNodesFTS returns []).
            continue;
        }
        let expr = match_expr(&terms);
        let sqlite = table
            .bm25(&expr)
            .unwrap_or_else(|e| panic!("FTS5 (sqlite3 {version}) rejected {expr:?}: {e}"));
        let port = port_bm25(&tokens, &terms);
        let ids = |rows: &[(i64, f64)]| rows.iter().map(|r| r.0).collect::<Vec<_>>();
        assert_eq!(
            ids(&port),
            ids(&sqlite),
            "matched rows for {query:?} ({expr}) (sqlite3 {version})"
        );
        // The order asks for 1e-9. On arm64 the port fuses the multiply-adds the C build fuses, so it is held to
        // the same bits there; elsewhere that is unverified and 1e-9 is the bar.
        for ((id, ours), (_, theirs)) in port.iter().zip(&sqlite) {
            if cfg!(target_arch = "aarch64") {
                assert_eq!(
                    ours.to_bits(),
                    theirs.to_bits(),
                    "bm25 of row {id} for {query:?}: port {ours}, FTS5 {theirs} (sqlite3 {version})"
                );
            } else {
                assert!(
                    (ours - theirs).abs() <= 1e-9,
                    "bm25 of row {id} for {query:?}: port {ours}, FTS5 {theirs} (sqlite3 {version})"
                );
            }
        }
        compared += 1;
        matched_rows += sqlite.len();
    }
    // Guard against a corpus or query generator that stops exercising anything.
    assert!(compared >= 200, "only {compared} queries reached FTS5 (sqlite3 {version})");
    assert!(
        matched_rows >= 2000,
        "only {matched_rows} matched rows compared (sqlite3 {version})"
    );
}

#[cfg(unix)]
pub(crate) fn r4_a_term_without_tokens_matches_nothing_and_raises_no_error() {
    let rows = [
        row("function:00", "alpha", Some("alpha -> beta")),
        row("function:01", "beta", Some("a - b")),
        row("function:02", "gamma", None),
    ];
    let table = OracleTable::new(&rows);
    let version = table.sqlite_version();
    // The fork keeps `->` and `-` as terms (fts_phrases), so FTS5 sees these expressions.
    assert_eq!(fts_phrases("->"), ["->"]);
    assert_eq!(
        table.bm25(&match_expr(&fts_phrases("->"))),
        Ok(vec![]),
        "\"->\" (sqlite3 {version})"
    );
    assert_eq!(
        table.bm25(&match_expr(&fts_phrases("-"))),
        Ok(vec![]),
        "\"-\" (sqlite3 {version})"
    );
    // Beside other terms such a phrase adds no rows and no score.
    let bm25 = |query: &str| {
        table
            .bm25(&match_expr(&fts_phrases(query)))
            .unwrap_or_else(|e| panic!("FTS5 (sqlite3 {version}) rejected {query:?}: {e}"))
    };
    let with = bm25("alpha -> beta");
    let without = bm25("alpha beta");
    assert_eq!(with, without, "with and without \"->\" (sqlite3 {version})");
    assert_eq!(with.len(), 2, "rows matched (sqlite3 {version})");
    let tokens: Vec<_> = rows.iter().map(port_tokens).collect();
    assert_eq!(
        port_bm25(&tokens, &fts_phrases("alpha -> beta")),
        with,
        "port vs FTS5 (sqlite3 {version})"
    );
}
