//! `IndexedProject::search_nodes_js_limit`: the fork CLI's `cg.searchNodes(query, { limit: parseInt(..) + 1, kinds
//! })` (codegraph.ts:1393-1399) given the JS number, over a project with a sidecar.
//!
//! Rows in `src/a.rs`: `a signInWithGoogle` (function), `b signIn` (method), `c render` (function).

use search_api::SearchRead;
use search_api::SearchResult;
use std::path::Path;
use std::time::{Duration, SystemTime};

use search::search::corpus::search_sidecar_path;
use shared::{Language, Node, NodeKind};

use crate::indexed_project_deprioritized_paths::deprioritized_loss;
use crate::test_project::{file_record, node, TestProject};

type Answer = Result<Vec<String>, String>;

fn named(id: &str, kind: NodeKind, name: &str) -> Node {
    Node { name: name.into(), qualified_name: name.into(), ..node(id, kind, "src/a.rs", Language::Rust) }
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
fn a_text_query_reads_the_fts_page_its_caught_error_and_the_like_limit() {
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
fn a_filter_only_query_reads_l_times_5_as_a_sqlite_limit() {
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
fn kinds_still_filter() {
    let project = project("js-limit-kinds");
    // Only the function `a` among the FTS hits; NaN still reaches LIKE's bound NaN.
    check(&project, "signIn", &[NodeKind::Function], &[(2.0, ok(&["a"])), (f64::NAN, mismatch())]);
    // The raw empty query with a kind: LIMIT -5, every method, uncut.
    check(&project, "", &[NodeKind::Method], &[(-1.0, ok(&["b"]))]);
    check(&project, "", &[NodeKind::Function], &[(-1.0, ok(&["c", "a"]))]);
}

#[path = "indexed_project_search_nodes_js_limit_pages.rs"]
mod pages;
