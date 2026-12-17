// codechi:test rit
//! `search_nodes_js_limit`: the fork's `searchNodes` given a JS-number limit L (queries.ts:1777-1914), over a real
//! index. Each case states the page size the fork hands each source and how SQLite (`LIMIT ?`, a bound double) or
//! `readFilteredPage` (queries.ts:1926-1945) reads it, then the final cut (queries.ts:1909-1911).
//!
//! The fixture, rows in this order (row ids 1-7):
//! `a1 alpha`, `a2 alphaBeta`, `z zeta` in `src/a.rs`; `a3 alphaBetaGamma`, `d delta` (a class), `b beta`, `m meta`
//! in `lib/b.rs`; every other node a function. By name in byte order: a1 a2 a3 b d m z.

use super::node_catalog::NodeCatalog;
use super::rank_fixture::{node, of_kind, RankIndex};
use super::search_nodes_js_limit::search_nodes_js_limit;
use super::search_options::SearchOptions;
use ::shared::Node;
use ::shared::NodeKind;

type Answer = Result<Vec<String>, String>;

fn nodes() -> Vec<Node> {
    vec![
        node("a1", "alpha", "src/a.rs"),
        node("a2", "alphaBeta", "src/a.rs"),
        node("z", "zeta", "src/a.rs"),
        node("a3", "alphaBetaGamma", "lib/b.rs"),
        of_kind(NodeKind::Class, node("d", "delta", "lib/b.rs")),
        node("b", "beta", "lib/b.rs"),
        node("m", "meta", "lib/b.rs"),
    ]
}

fn search(index: &mut RankIndex, query: &str, options: &SearchOptions, limit: f64) -> Answer {
    let mut catalog = NodeCatalog::default();
    search_nodes_js_limit(
        &index.store,
        &mut catalog,
        &mut index.reader,
        query,
        options,
        limit,
    )
    .map(|hits| hits.into_iter().map(|hit| hit.node.id).collect())
}

fn ok(ids: &[&str]) -> Answer {
    Ok(ids.iter().map(|id| id.to_string()).collect())
}

fn mismatch() -> Answer {
    Err("datatype mismatch".to_string())
}

/// Assert the answer for each `(L, expected)` of `cases` on `query`.
fn check(index: &mut RankIndex, query: &str, cases: &[(f64, Answer)]) {
    for (limit, expected) in cases {
        let got = search(index, query, &SearchOptions::default(), *limit);
        assert_eq!(&got, expected, "query {query:?}, L = {limit}");
    }
}

#[test]
fn rit_a_filter_only_query_without_field_filters_reads_l_times_5_as_a_sqlite_limit() {
    let mut index = RankIndex::new("js-filter-only", &nodes(), true);
    // searchAllByFilters' `LIMIT ? OFFSET ?` (queries.ts:1973) with L * 5 (:1815). The functions by name: a1 a2 a3
    // b m z, all rescored with the raw query to 1 + 10 (no name or path bonus for `kind:function`), so a tie in name
    // order; then the cut (:1909).
    check(
        &mut index,
        "kind:function",
        &[
            // LIMIT 0: no rows, nothing to rescore.
            (0.0, ok(&[])),
            // LIMIT -5: no limit, six rows; slice(0, -1) drops the last.
            (-1.0, ok(&["a1", "a2", "a3", "b", "m"])),
            // NaN binds as NULL, ±Inf and 12.5 are not integers: SQLite throws, uncaught.
            (f64::NAN, mismatch()),
            (f64::INFINITY, mismatch()),
            (f64::NEG_INFINITY, mismatch()),
            (2.5, mismatch()),
            // LIMIT 10: six rows, cut to 2.
            (2.0, ok(&["a1", "a2"])),
        ],
    );
}

#[test]
fn rit_a_filter_only_query_with_a_path_filter_reads_l_times_5_as_a_filtered_page() {
    let mut index = RankIndex::new("js-filter-path", &nodes(), true);
    // readFilteredPage (queries.ts:1934, :1943) with L * 5: 0 gives none, a positive integer that many, anything
    // else every row; never an error. The functions in `src/`: a1 a2 z, tied after rescoring (the `path:src` word
    // scores the same `src/` for each), then the cut (:1909).
    check(
        &mut index,
        "kind:function path:src",
        &[
            (0.0, ok(&[])),
            // -5: every row; slice(0, -1) drops the last.
            (-1.0, ok(&["a1", "a2"])),
            // NaN: every row; `length > NaN` is false, so no cut.
            (f64::NAN, ok(&["a1", "a2", "z"])),
            // +Inf: every row; `length > Infinity` is false.
            (f64::INFINITY, ok(&["a1", "a2", "z"])),
            // -Inf: every row; slice(0, -Infinity) is empty.
            (f64::NEG_INFINITY, ok(&[])),
            // 12.5: never `=== length`, every row; slice(0, 2.5) keeps 2.
            (2.5, ok(&["a1", "a2"])),
            // 10: three rows, cut to 2.
            (2.0, ok(&["a1", "a2"])),
        ],
    );
}

#[test]
fn rit_the_raw_empty_query_is_paged_by_sqlite_and_never_cut() {
    let mut index = RankIndex::new("js-empty", &nodes(), true);
    // An empty query: searchAllByFilters with L * 5 under `LIMIT ?` (queries.ts:1973); not rescored or cut, since
    // the raw query is empty (:1885). Every node by name: a1 a2 a3 b d m z.
    check(
        &mut index,
        "",
        &[
            (0.0, ok(&[])),
            // LIMIT -5: every row, uncut.
            (-1.0, ok(&["a1", "a2", "a3", "b", "d", "m", "z"])),
            (f64::NAN, mismatch()),
            (f64::INFINITY, mismatch()),
            (f64::NEG_INFINITY, mismatch()),
            (2.5, mismatch()),
            // LIMIT 10: all seven, uncut (no cut to 2).
            (2.0, ok(&["a1", "a2", "a3", "b", "d", "m", "z"])),
            // LIMIT 5: the first five by name, uncut.
            (1.0, ok(&["a1", "a2", "a3", "b", "d"])),
        ],
    );
}

#[test]
fn rit_a_text_hit_in_the_sidecar_reads_the_fts_page_and_its_caught_error() {
    let mut index = RankIndex::new("js-fts", &nodes(), true);
    // FTS `"alpha"*` hits a1 a2 a3 (equal bm25: same token counts); rescored with `alpha`: a1 +80 (exact), a2 +27,
    // a3 +21 (prefix bonus), so a1 a2 a3. The FTS page is max(L * 5, 100) (queries.ts:2169) under `LIMIT ?`
    // (:2206); its error is caught (:2214) and LIKE runs with L under `LIMIT ?` (:2291), uncaught.
    check(
        &mut index,
        "alpha",
        &[
            // LIMIT 100: three hits; slice(0, 0) is empty.
            (0.0, ok(&[])),
            // max(-5, 100) = 100: three hits; slice(0, -1) drops the last.
            (-1.0, ok(&["a1", "a2"])),
            // max(NaN, 100) is NaN: FTS throws, caught; LIKE binds NaN: thrown.
            (f64::NAN, mismatch()),
            // max(Inf, 100) is Inf: the same.
            (f64::INFINITY, mismatch()),
            // max(-Inf, 100) = 100: three hits; slice(0, -Infinity) is empty.
            (f64::NEG_INFINITY, ok(&[])),
            // max(12.5, 100) = 100: three hits; slice(0, 2.5) keeps 2.
            (2.5, ok(&["a1", "a2"])),
            (2.0, ok(&["a1", "a2"])),
        ],
    );
}

#[test]
fn rit_a_caught_fts_error_keeps_the_sidecar_reader() {
    let mut index = RankIndex::new("js-fts-reader", &nodes(), true);
    // The FTS error under NaN is the statement's (queries.ts:2214), not a sidecar failure: the reader stays.
    assert_eq!(
        search(&mut index, "alpha", &SearchOptions::default(), f64::NAN),
        mismatch()
    );
    assert!(index.reader.is_some());
    assert_eq!(
        search(&mut index, "alpha", &SearchOptions::default(), 2.0),
        ok(&["a1", "a2"])
    );
    assert!(index.reader.is_some());
}

#[test]
fn rit_a_text_hit_without_a_sidecar_reads_l_as_the_like_sqlite_limit() {
    let mut index = RankIndex::new("js-like", &nodes(), false);
    assert!(index.reader.is_none());
    // LIKE `%alpha%` (queries.ts:2224-2300) with L under `LIMIT ?` (:2291): a1 (1.0), a2 (0.9, 9 long), a3 (0.9, 14
    // long); rescored a1 a2 a3 as with FTS.
    check(
        &mut index,
        "alpha",
        &[
            // LIMIT 0: no rows; fuzzy then stops at once (`0 >= 0`, :2026): nothing.
            (0.0, ok(&[])),
            // LIMIT -1: three rows; slice(0, -1) drops the last.
            (-1.0, ok(&["a1", "a2"])),
            (f64::NAN, mismatch()),
            (f64::INFINITY, mismatch()),
            (f64::NEG_INFINITY, mismatch()),
            (2.5, mismatch()),
            // LIMIT 2: a1 a2; cut to 2.
            (2.0, ok(&["a1", "a2"])),
        ],
    );
}

#[test]
fn rit_an_ascii_word_in_no_name_passes_no_limit_to_sqlite() {
    let mut index = RankIndex::new("js-like-gate", &nodes(), false);
    // `qqqq` is ASCII alphanumeric and in no lowered name or qualified run: LIKE answers [] before any SQL
    // (queries.ts:2234-2240), so NaN is never bound. Fuzzy under NaN looks up slice(0, NaN) = no names (:2021).
    check(
        &mut index,
        "qqqq",
        &[(f64::NAN, ok(&[])), (f64::INFINITY, ok(&[]))],
    );
}

#[test]
fn rit_a_fuzzy_only_typo_follows_the_js_cap_and_stop_rules() {
    let mut index = RankIndex::new("js-fuzzy", &nodes(), true);
    // `xeta`: no FTS token starts with it, and it is in no name or qualified run (LIKE's gate: [] with no SQL).
    // Fuzzy (queries.ts:1985-2050), distance 1 for 4 units: beta, meta, zeta, in byte order, one node each; all tie
    // after rescoring (0.5 + 10, no bonus), so b m z. Cap slice(0, max(L * 2, 50)) (:2020); stop
    // `results.length >= L` before each name and after each push (:2026, :2048).
    check(
        &mut index,
        "xeta",
        &[
            // 0 >= 0 at once.
            (0.0, ok(&[])),
            // 0 >= -1 at once.
            (-1.0, ok(&[])),
            // slice(0, NaN): no names to look up.
            (f64::NAN, ok(&[])),
            // Every name, never stopped; `length > Infinity` is false.
            (f64::INFINITY, ok(&["b", "m", "z"])),
            // max(-Inf, 50) = 50, but 0 >= -Infinity at once.
            (f64::NEG_INFINITY, ok(&[])),
            // Stops at 3 (3 >= 2.5); slice(0, 2.5) keeps 2.
            (2.5, ok(&["b", "m"])),
            // Stops at 2.
            (2.0, ok(&["b", "m"])),
        ],
    );
}

#[test]
fn rit_a_text_query_with_a_path_filter_reads_filtered_pages_and_never_errs() {
    // `alpha path:src`: FTS (with a sidecar) or LIKE (without) through readFilteredPage (queries.ts:2204, :2289): the
    // hits in `src/` are a1 a2, rescored a1 a2.
    let mut fts = RankIndex::new("js-text-path-fts", &nodes(), true);
    check(
        &mut fts,
        "alpha path:src",
        &[
            // max(0, 100) = 100: two hits; slice(0, 0) is empty.
            (0.0, ok(&[])),
            // 100: two hits; slice(0, -1) drops the last.
            (-1.0, ok(&["a1"])),
            // NaN: every row (no error); `length > NaN` is false, so uncut.
            (f64::NAN, ok(&["a1", "a2"])),
            (f64::INFINITY, ok(&["a1", "a2"])),
            // 100: two hits; slice(0, -Infinity) is empty.
            (f64::NEG_INFINITY, ok(&[])),
            (2.5, ok(&["a1", "a2"])),
            (2.0, ok(&["a1", "a2"])),
        ],
    );
    assert!(fts.reader.is_some());
    let mut like = RankIndex::new("js-text-path-like", &nodes(), false);
    check(
        &mut like,
        "alpha path:src",
        &[
            // readFilteredPage(0) is empty; fuzzy stops at once.
            (0.0, ok(&[])),
            // NaN, 2.5 and -Inf page every row: no error; NaN is uncut, 2.5 keeps 2, -Inf keeps none.
            (f64::NAN, ok(&["a1", "a2"])),
            (2.5, ok(&["a1", "a2"])),
            (f64::NEG_INFINITY, ok(&[])),
        ],
    );
}

#[test]
fn rit_the_options_limit_is_not_read() {
    let mut index = RankIndex::new("js-options-limit", &nodes(), true);
    let options = SearchOptions {
        limit: 1,
        ..SearchOptions::default()
    };
    // L = +Inf rules: every fuzzy name, uncut, whatever `options.limit` says.
    assert_eq!(
        search(&mut index, "xeta", &options, f64::INFINITY),
        ok(&["b", "m", "z"])
    );
}
