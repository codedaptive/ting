// codechi:test rit
//! `search`, `callers`, `callees` and `impact` end to end: a small Rust
//! repository indexed by sync's `index_repo`, called through the tools' `Tool`s as the server calls them.
//!
//! The answers follow the fork's MCP form (`handleSearch` and `handleImpact` in tools.ts at f2b04c92;
//! `handleCallers` and `handleCallees` at 4fdda779). Some tests name a parity golden whose query shape they use
//! (`crates/tessera/tests/parity/queries.tsv`); those goldens are the fork's CLI, whose text is the CLI's own.

use serde_json::json;

use crate::indexed_repo::IndexedRepo;

const LIB: &str = "pub mod shape;\n\
pub fn area(r: f64) -> f64 {\n    helper(r) * r\n}\n\
fn helper(r: f64) -> f64 {\n    r\n}\n\
pub fn report() -> f64 {\n    area(2.0) + helper(1.0)\n}\n";

const SHAPE: &str = "pub struct Circle {\n    pub r: f64,\n}\n\
impl Circle {\n    pub fn new(r: f64) -> Self {\n        Circle { r }\n    }\n\
    pub fn area(&self) -> f64 {\n        crate::area(self.r)\n    }\n}\n";

/// The repository every test here reads, indexed once.
fn repo() -> &'static IndexedRepo {
    IndexedRepo::shared("nav", &[("src/lib.rs", LIB), ("src/shape.rs", SHAPE)])
}

/// The `- name (kind) - path:line` lines of a list answer.
fn list_lines(text: &str) -> Vec<&str> {
    text.lines().filter(|l| l.starts_with("- ")).collect()
}

#[test]
fn rit_search_lists_the_hits_in_the_node_searchs_order() {
    // The query of golden search/memory-store.txt (`query MemoryStore -l 10`).
    let repo = repo();
    let text = repo.text("search", json!({"query": "area", "limit": 10}));
    let hits = repo.project().search_nodes("area", &[], 10).unwrap();
    assert!(!hits.is_empty());
    let mut expected = vec![
        format!("**Search Results ({} found)**", hits.len()),
        String::new(),
    ];
    for hit in &hits {
        let node = &hit.node;
        expected.push(format!("**{}** ({})", node.name, node.kind));
        expected.push(format!("{}:{}", node.file_path, node.start_line));
        if let Some(signature) = &node.signature {
            expected.push(format!("`{signature}`"));
        }
        expected.push(String::new());
    }
    assert_eq!(text, format!("{}\n\nIndex: no revision write 1", expected.join("\n")));
    assert!(text.contains("**area** (function)\nsrc/lib.rs:2"), "{text}");
}

#[test]
fn rit_search_by_kind_keeps_that_kind() {
    // The query of golden search/insert-entry-methods.txt (`query insertEntry -k method`).
    let repo = repo();
    let text = repo.text(
        "search",
        json!({"query": "area", "kind": "method"}),
    );
    assert!(
        text.starts_with("**Search Results (1 found)**\n\n**area** (method)\nsrc/shape.rs:"),
        "{text}"
    );
    let none = repo.text("search", json!({"query": "zzzqqq"}));
    assert_eq!(none, "No results found for \"zzzqqq\"\n\nIndex: no revision write 1");
}

#[test]
fn rit_callers_list_the_calling_functions() {
    // The query of golden callers/insert-entry.txt (`callers insertEntry -l 10`).
    let repo = repo();
    let text = repo.text(
        "callers",
        json!({"symbol": "helper", "limit": 10}),
    );
    assert!(
        text.starts_with("**Callers of helper (2 found)**\n\n"),
        "{text}"
    );
    let mut lines = list_lines(&text);
    lines.sort_unstable();
    assert_eq!(
        lines,
        [
            "- area (function) - src/lib.rs:3",
            "- report (function) - src/lib.rs:9"
        ]
    );
    let cut = repo.text("callers", json!({"symbol": "helper", "limit": 1}));
    assert!(
        cut.ends_with("\n\n> Showing 1 of 2 callers; pass `limit` (up to 100) to widen.\n\nMay be missing edges: cut short by the limit of 1\nIndex: no revision write 1"),
        "{cut}"
    );
}

#[test]
fn rit_callers_of_a_shared_name_are_per_definition_and_file_narrows() {
    // The query of golden callers/dispatch.txt (`callers dispatch -f <file>`).
    let repo = repo();
    let both = repo.text("callers", json!({"symbol": "area"}));
    assert!(
        both.starts_with("**Callers of area — 2 distinct definitions (narrow with `file`)**\n\n**"),
        "{both}"
    );
    let narrowed = repo.text(
        "callers",
        json!({"symbol": "area", "file": "src/lib.rs"}),
    );
    assert!(narrowed.starts_with("**Callers of area ("), "{narrowed}");
    assert!(
        list_lines(&narrowed).contains(&"- report (function) - src/lib.rs:9"),
        "{narrowed}"
    );
    assert!(!narrowed.contains("Aggregated results"), "{narrowed}");
}

#[test]
fn rit_callees_list_what_the_symbol_calls() {
    // The query of golden callees/insert-entry.txt (`callees insertEntry -l 10`).
    let repo = repo();
    let text = repo.text(
        "callees",
        json!({"symbol": "report", "limit": 10}),
    );
    assert!(text.starts_with("**Callees of report ("), "{text}");
    let lines = list_lines(&text);
    assert!(
        lines.contains(&"- helper (function) - src/lib.rs:5"),
        "{text}"
    );
}

#[test]
fn rit_impact_groups_the_affected_symbols_by_file() {
    // The query of golden impact/dispatch-depth1.txt (`impact dispatch -f <file> -d 1`).
    let repo = repo();
    let text = repo.text("impact", json!({"symbol": "helper", "depth": 1}));
    assert!(
        text.starts_with("**Impact: \"helper\" affects 3 symbols**\n\n**src/lib.rs:**\n"),
        "{text}"
    );
    let names = text.lines().nth(3).unwrap();
    let mut names: Vec<&str> = names.split(", ").collect();
    names.sort_unstable();
    assert_eq!(names, ["area:2", "helper:5", "report:8"]);
}

#[test]
fn rit_a_mistyped_symbol_is_not_found_with_a_did_you_mean() {
    // No golden runs this query: the fork's findAllSymbols note (named-symbol-flow.ts), not in queries.tsv.
    let repo = repo();
    let text = repo.text("callers", json!({"symbol": "helpr"}));
    assert!(
        text.starts_with("No symbol \"helpr\" found in the index\n\n> **Note:** no symbol named \"helpr\". Did you mean: "),
        "{text}"
    );
    assert!(text.contains("helper"), "{text}");
}

#[test]
fn rit_a_missing_symbol_argument_is_the_forks_error() {
    // No golden runs this query: the fork's validateString answer, which the CLI cannot send.
    let repo = repo();
    let result = repo.call("impact", json!({}));
    assert!(result.is_error);
    assert_eq!(
        result.content[0].text,
        "Error: symbol must be a non-empty string"
    );
}
