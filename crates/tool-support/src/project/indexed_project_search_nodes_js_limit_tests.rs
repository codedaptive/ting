// codechi:test rit
//! `IndexedProject::search_nodes_js_limit`: the fork CLI's `cg.searchNodes(query, { limit: parseInt(..) + 1, kinds
//! })` (codegraph.ts:1393-1399) given the JS number, over a project with a sidecar.
//!
//! Rows in `src/a.rs`: `a signInWithGoogle` (function), `b signIn` (method), `c render` (function).

use std::path::Path;
use std::time::{Duration, SystemTime};

use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;
use ::search::search::corpus::search_sidecar_path;
use ::search::search::rank::SearchResult;

use super::indexed_project_deprioritized_paths_tests::deprioritized_loss;
use super::test_project::{file_record, node, TestProject};

type Answer = Result<Vec<String>, String>;

fn named(id: &str, kind: NodeKind, name: &str) -> Node {
    Node {
        name: name.into(),
        qualified_name: name.into(),
        ..node(id, kind, "src/a.rs", Language::Rust)
    }
}

fn project(label: &str) -> TestProject {
    let rows = [
        named("a", NodeKind::Function, "signInWithGoogle"),
        named("b", NodeKind::Method, "signIn"),
        named("c", NodeKind::Function, "render"),
    ];
    let files = [file_record("src/a.rs", Language::Rust, 3)];
    TestProject::with_rows(label, &rows, &[], &files, true)
}

fn search(project: &TestProject, query: &str, kinds: &[NodeKind], limit: f64) -> Answer {
    project
        .open()
        .search_nodes_js_limit(query, kinds, limit)
        .map(|hits| hits.into_iter().map(|hit| hit.node.id).collect())
}

fn ok(ids: &[&str]) -> Answer {
    Ok(ids.iter().map(|id| id.to_string()).collect())
}

fn mismatch() -> Answer {
    Err("datatype mismatch".to_string())
}

fn check(project: &TestProject, query: &str, kinds: &[NodeKind], cases: &[(f64, Answer)]) {
    for (limit, expected) in cases {
        let got = search(project, query, kinds, *limit);
        assert_eq!(&got, expected, "query {query:?}, kinds {kinds:?}, L = {limit}");
    }
}

#[test]
fn rit_a_text_query_reads_the_fts_page_its_caught_error_and_the_like_limit() {
    let project = project("js-limit-text");
    // FTS `"signIn"*` hits a and b; rescored b (exact +80, method +10) then a (prefix +21, function +10). FTS page
    // max(L * 5, 100) (queries.ts:2169); NaN and +Inf make it throw, caught, and LIKE binds L (:2291), uncaught.
    check(
        &project,
        "signIn",
        &[],
        &[
            (0.0, ok(&[])),
            (-1.0, ok(&["b"])),
            (f64::NAN, mismatch()),
            (f64::INFINITY, mismatch()),
            (f64::NEG_INFINITY, ok(&[])),
            (2.5, ok(&["b", "a"])),
            (2.0, ok(&["b", "a"])),
        ],
    );
}

#[test]
fn rit_a_filter_only_query_reads_l_times_5_as_a_sqlite_limit() {
    let project = project("js-limit-filter");
    // searchAllByFilters' `LIMIT ?` with L * 5 (queries.ts:1815, :1973): the functions by name, c (`render`) then a,
    // tied after rescoring; then the cut (:1909).
    check(
        &project,
        "kind:function",
        &[],
        &[
            (0.0, ok(&[])),
            (-1.0, ok(&["c"])),
            (f64::NAN, mismatch()),
            (f64::INFINITY, mismatch()),
            (f64::NEG_INFINITY, mismatch()),
            (2.5, mismatch()),
            (2.0, ok(&["c", "a"])),
        ],
    );
}

#[test]
fn rit_kinds_still_filter() {
    let project = project("js-limit-kinds");
    // Only the function `a` among the FTS hits; NaN still reaches LIKE's bound NaN.
    check(
        &project,
        "signIn",
        &[NodeKind::Function],
        &[(2.0, ok(&["a"])), (f64::NAN, mismatch())],
    );
    // The raw empty query with a kind: LIMIT -5, every method, uncut.
    check(&project, "", &[NodeKind::Method], &[(-1.0, ok(&["b"]))]);
    check(&project, "", &[NodeKind::Function], &[(-1.0, ok(&["c", "a"]))]);
}

/// A wider project, for the other paths. In `src/a.rs`: `a signInWithGoogle`, `b signIn` (a method), `c render`, `r
/// reset`; in `lib/b.rs`: `g signInLater`, `e beta`, `m meta`, `z zeta`; every other node a function. By name in
/// byte order: e m c r b g a z. With `sidecar` false, the sidecar file is garbage, so the search has no reader.
fn wide(label: &str, sidecar: bool) -> TestProject {
    let at = |id: &str, kind: NodeKind, name: &str, path: &str| Node {
        name: name.into(),
        qualified_name: name.into(),
        ..node(id, kind, path, Language::Rust)
    };
    let rows = [
        at("a", NodeKind::Function, "signInWithGoogle", "src/a.rs"),
        at("b", NodeKind::Method, "signIn", "src/a.rs"),
        at("c", NodeKind::Function, "render", "src/a.rs"),
        at("r", NodeKind::Function, "reset", "src/a.rs"),
        at("g", NodeKind::Function, "signInLater", "lib/b.rs"),
        at("e", NodeKind::Function, "beta", "lib/b.rs"),
        at("m", NodeKind::Function, "meta", "lib/b.rs"),
        at("z", NodeKind::Function, "zeta", "lib/b.rs"),
    ];
    let files = [
        file_record("src/a.rs", Language::Rust, 4),
        file_record("lib/b.rs", Language::Rust, 4),
    ];
    let project = TestProject::with_rows(label, &rows, &[], &files, sidecar);
    if !sidecar {
        let db = project.root().join(::store::location::DEFAULT_INDEX_DIR).join(::store::location::DATABASE_FILENAME);
        std::fs::write(search_sidecar_path(&db), b"not sqlite").unwrap();
    }
    project
}

#[test]
fn rit_the_raw_empty_query_is_paged_by_sqlite_and_never_cut() {
    let project = wide("js-limit-empty", true);
    // searchAllByFilters with L * 5 under `LIMIT ?` (queries.ts:1815, :1973); an empty raw query is neither
    // rescored nor cut (:1885).
    check(
        &project,
        "",
        &[],
        &[
            (0.0, ok(&[])),
            // LIMIT -5: every row.
            (-1.0, ok(&["e", "m", "c", "r", "b", "g", "a", "z"])),
            (f64::NAN, mismatch()),
            (f64::INFINITY, mismatch()),
            (f64::NEG_INFINITY, mismatch()),
            (2.5, mismatch()),
            // LIMIT 10: all eight, uncut.
            (2.0, ok(&["e", "m", "c", "r", "b", "g", "a", "z"])),
            // LIMIT 5: the first five by name.
            (1.0, ok(&["e", "m", "c", "r", "b"])),
        ],
    );
}

#[test]
fn rit_a_filter_only_query_with_a_path_filter_reads_a_filtered_page() {
    let project = wide("js-limit-filter-path", true);
    // readFilteredPage with L * 5 (queries.ts:1815, :1934, :1943): 0 none, a positive integer that many, else every
    // row. The functions in `src/` by name, c r a, tie after rescoring; then the cut (:1909).
    check(
        &project,
        "kind:function path:src",
        &[],
        &[
            (0.0, ok(&[])),
            // Every row; slice(0, -1) drops the last.
            (-1.0, ok(&["c", "r"])),
            // Every row; `length > NaN` and `length > Infinity` are false.
            (f64::NAN, ok(&["c", "r", "a"])),
            (f64::INFINITY, ok(&["c", "r", "a"])),
            // Every row; slice(0, -Infinity) is empty.
            (f64::NEG_INFINITY, ok(&[])),
            // 12.5 never equals the page length: every row; slice(0, 2.5) keeps 2.
            (2.5, ok(&["c", "r"])),
            (2.0, ok(&["c", "r"])),
        ],
    );
}

#[test]
fn rit_a_text_hit_without_a_readable_sidecar_reads_l_as_the_like_sqlite_limit() {
    let project = wide("js-limit-like", false);
    // LIKE `%signIn%` with L under `LIMIT ?` (queries.ts:2291), uncaught: b (1.0), g (0.9, 11 long), a (0.9, 16
    // long); rescored b (+80), g (+26), a (+21).
    check(
        &project,
        "signIn",
        &[],
        &[
            // LIMIT 0: none; fuzzy stops at once (`0 >= 0`, :2026).
            (0.0, ok(&[])),
            // LIMIT -1: all three; slice(0, -1) drops the last.
            (-1.0, ok(&["b", "g"])),
            (f64::NAN, mismatch()),
            (f64::INFINITY, mismatch()),
            (f64::NEG_INFINITY, mismatch()),
            (2.5, mismatch()),
            (2.0, ok(&["b", "g"])),
        ],
    );
}

#[test]
fn rit_a_fuzzy_only_typo_follows_the_js_cap_and_stop_rules() {
    let project = wide("js-limit-fuzzy", true);
    // `xeta`: no FTS hit, and LIKE's gate (queries.ts:2234-2240) answers [] with no SQL. Fuzzy at distance 1: beta,
    // meta, zeta (e m z), tied after rescoring. Cap slice(0, max(L * 2, 50)) (:2020-2021); stop `length >= L`
    // (:2026, :2048).
    check(
        &project,
        "xeta",
        &[],
        &[
            (0.0, ok(&[])),
            (-1.0, ok(&[])),
            // slice(0, NaN): no names looked up.
            (f64::NAN, ok(&[])),
            // Every name, never stopped, uncut.
            (f64::INFINITY, ok(&["e", "m", "z"])),
            // `0 >= -Infinity` at once.
            (f64::NEG_INFINITY, ok(&[])),
            // Stops at 3; slice(0, 2.5) keeps 2.
            (2.5, ok(&["e", "m"])),
            (2.0, ok(&["e", "m"])),
        ],
    );
}

#[test]
fn rit_a_text_query_with_a_path_filter_reads_filtered_pages_and_never_errs() {
    let project = wide("js-limit-text-path", true);
    // FTS `"signIn"*` hits a b g; `path:src` keeps a b through readFilteredPage (queries.ts:2204) with max(L * 5,
    // 100); rescored b then a; then the cut (:1909).
    check(
        &project,
        "signIn path:src",
        &[],
        &[
            // A page of 100: two hits; slice(0, 0) is empty.
            (0.0, ok(&[])),
            (-1.0, ok(&["b"])),
            // NaN: every row, no error; uncut.
            (f64::NAN, ok(&["b", "a"])),
            (f64::INFINITY, ok(&["b", "a"])),
            // A page of 100; slice(0, -Infinity) is empty.
            (f64::NEG_INFINITY, ok(&[])),
            (2.5, ok(&["b", "a"])),
            (2.0, ok(&["b", "a"])),
        ],
    );
}

/// Two functions named `usage`: `product` in `src/meter.rs`, and `helper` under `optional-skills/`, the path the
/// config names. Without the config the helper ranks first, its path naming the query.
fn usage_project(label: &str) -> TestProject {
    let at = |id: &str, path: &str| Node {
        file_path: path.into(),
        ..named(id, NodeKind::Function, "usage")
    };
    let rows = [
        at("product", "src/meter.rs"),
        at("helper", "optional-skills/usage/scripts/helper.rs"),
    ];
    let files = [
        file_record("src/meter.rs", Language::Rust, 1),
        file_record("optional-skills/usage/scripts/helper.rs", Language::Rust, 1),
    ];
    TestProject::with_rows(label, &rows, &[], &files, true)
}

/// Write `ccting.json` under `root`, its mtime at `secs` after the epoch, so a reload is seen
/// without a sleep.
fn write_config(root: &Path, body: &str, secs: u64) {
    let path = root.join(::source_files::PROJECT_CONFIG_FILENAME);
    std::fs::write(&path, body).unwrap();
    let mtime = SystemTime::UNIX_EPOCH + Duration::from_secs(secs);
    std::fs::OpenOptions::new()
        .write(true)
        .open(&path)
        .unwrap()
        .set_times(std::fs::FileTimes::new().set_modified(mtime))
        .unwrap();
}

/// The ranked ids and scores, for comparing whole answers.
fn ranked(hits: &[SearchResult]) -> Vec<(String, f64)> {
    hits.iter().map(|hit| (hit.node.id.clone(), hit.score)).collect()
}

fn score_of(hits: &[SearchResult], id: &str) -> f64 {
    hits.iter()
        .find(|hit| hit.node.id == id)
        .unwrap_or_else(|| panic!("{id} is not a hit"))
        .score
}

#[test]
fn rit_deprioritize_config_js_limit_ranks_the_deprioritized_symbol_below_the_product_one_as_search_nodes_does() {
    let plain = usage_project("js-limit-deprioritize-plain");
    let configured = usage_project("js-limit-deprioritize-configured");
    write_config(configured.root(), r#"{"deprioritize": ["optional-skills/"]}"#, 1_900_000_200);
    let before = plain.open().search_nodes_js_limit("usage", &[], 10.0).unwrap();
    let open = configured.open();
    let after = open.search_nodes_js_limit("usage", &[], 10.0).unwrap();
    let ids: Vec<&str> = after.iter().map(|hit| hit.node.id.as_str()).collect();
    assert_eq!(ids, ["product", "helper"], "the deprioritized helper ranks below the product");
    let loss = score_of(&before, "helper") - score_of(&after, "helper");
    let expected = deprioritized_loss("usage", "usage");
    assert!((loss - expected).abs() < 1e-9, "helper lost {loss}, expected {expected}");
    assert_eq!(score_of(&before, "product"), score_of(&after, "product"));
    let counted = open.search_nodes("usage", &[], 10).unwrap();
    assert_eq!(ranked(&after), ranked(&counted), "the same ranking search_nodes gives");
}

/// Passes before and after the change by design: the guard that the predicate acts only when a config names a path.
#[test]
fn rit_deprioritize_config_js_limit_without_a_config_keeps_the_order_and_scores() {
    let project = usage_project("js-limit-deprioritize-none");
    let open = project.open();
    let hits = open.search_nodes_js_limit("usage", &[], 10.0).unwrap();
    let ids: Vec<&str> = hits.iter().map(|hit| hit.node.id.as_str()).collect();
    assert_eq!(ids, ["helper", "product"], "the helper's path names the query");
    assert_eq!(ranked(&hits), ranked(&open.search_nodes("usage", &[], 10).unwrap()));
}

#[test]
fn rit_deprioritize_config_js_limit_rereads_the_config_on_each_call_of_one_open_project() {
    let project = usage_project("js-limit-deprioritize-reread");
    let open = project.open();
    let first = ranked(&open.search_nodes_js_limit("usage", &[], 10.0).unwrap());
    write_config(project.root(), r#"{"deprioritize": ["optional-skills/"]}"#, 1_900_000_201);
    let damped = open.search_nodes_js_limit("usage", &[], 10.0).unwrap();
    assert_eq!(damped[0].node.id, "product", "the config written after the first call is read");
    write_config(project.root(), r#"{"deprioritize": []}"#, 1_900_000_202);
    let cleared = ranked(&open.search_nodes_js_limit("usage", &[], 10.0).unwrap());
    assert_eq!(cleared, first, "an emptied list restores the first answer");
}
