// codechi:test rit
//! `node` end to end: a small Rust repository indexed by sync's `index_repo`, called through the tools'
//! `Tool` as the server calls it. The answers follow the fork's MCP form (`handleNode`, `handleFileView` in tools.ts
//! at f2b04c92, with `formatTrail` at 4fdda779). Some tests name a parity golden whose query shape they use
//! (`crates/tessera/tests/parity/queries.tsv`).

use serde_json::json;
use ::graph::graph::reader::GraphReader;
use ::tool_node::handlers::node::dependents_summary;

use crate::indexed_repo::IndexedRepo;

const MOD: &str = "pub mod run;\n\
pub fn dispatch(command: u8) -> u8 {\n    start(command)\n}\n\
fn start(command: u8) -> u8 {\n    command\n}\n\
pub fn run_all() {\n    dispatch(1);\n}\n";

const RUN: &str = "pub fn go(c: u8) -> u8 {\n    c\n}\npub fn start(c: u8) -> u8 {\n    c + 1\n}\n";

const MAIN: &str = "mod commands;\nfn main() {}\n";

const FILES: &[(&str, &str)] = &[
    ("src/commands/mod.rs", MOD),
    ("src/commands/run.rs", RUN),
    ("src/main.rs", MAIN),
];

/// The repository the read-only tests here share, indexed once.
fn repo() -> &'static IndexedRepo {
    IndexedRepo::shared("node", FILES)
}

#[test]
fn rit_a_symbol_in_a_file_is_its_place_source_and_trail() {
    // The query of golden node/dispatch-in-file.txt (`node dispatch -f <file>`), with includeCode.
    let repo = repo();
    let text = repo.text(
        "node",
        json!({"symbol": "dispatch", "file": "src/commands/mod.rs", "includeCode": true}),
    );
    assert!(
        text.starts_with(
            "**dispatch** (function)\n\n**Location:** src/commands/mod.rs:2\n**Signature:** `"
        ),
        "{text}"
    );
    assert!(
        text.contains("\n\n```rust\n2\tpub fn dispatch(command: u8) -> u8 {\n3\t    start(command)\n4\t}\n```\n"),
        "{text}"
    );
    assert!(
        text.contains("\n**Trail — node any of these to follow it (no Read needed)**\n"),
        "{text}"
    );
    assert!(
        text.contains("**Calls →** start (src/commands/mod.rs:5)"),
        "{text}"
    );
    let call_line = MOD.lines().position(|line| line.trim() == "dispatch(1);").unwrap() + 1;
    assert!(
        text.contains(&format!("**Called by ←** run_all (src/commands/mod.rs:{call_line})")),
        "{text}"
    );
}

#[test]
fn rit_a_file_alone_is_read_with_its_blast_radius() {
    // The query of golden node/commands-mod-lines.txt (`node -f <file> --offset 20 --limit 40`), in small.
    let repo = repo();
    let text = repo.text(
        "node",
        json!({"file": "commands/mod.rs", "offset": 2, "limit": 2}),
    );
    let dependents = repo
        .project()
        .graph()
        .dependent_file_paths("src/commands/mod.rs");
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(
        lines[0],
        format!(
            "**src/commands/mod.rs** — 11 lines, 3 symbols · {}",
            dependents_summary(&dependents)
        )
    );
    assert_eq!(
        lines[1..4],
        [
            "",
            "2\tpub fn dispatch(command: u8) -> u8 {",
            "3\t    start(command)"
        ]
    );
    assert_eq!(
        lines[5],
        "(lines 2–3 of 11 — pass `offset`/`limit` for another range, or `node <symbol>` for one symbol in full)"
    );
}

#[test]
fn rit_symbols_only_is_the_files_symbol_map() {
    // The query of golden node/commands-mod-symbols.txt (`node -f <file> --symbols-only`).
    let repo = repo();
    let text = repo.text(
        "node",
        json!({"file": "src/commands/mod.rs", "symbolsOnly": true}),
    );
    assert!(text.starts_with("**src/commands/mod.rs** — "), "{text}");
    assert!(text.contains("\n\n**Symbols**\n"), "{text}");
    assert!(text.contains("- `dispatch` (function) "), "{text}");
    assert!(text.contains("- `run_all` (function) "), "{text}");
    assert!(text.ends_with(
        "\n\n> Drop `symbolsOnly` (or pass `offset`/`limit`) to read the source, like Read.\n\nIndex: no revision write 1"
    ), "{text}");
}

#[test]
fn rit_a_changed_file_shows_no_source_and_is_listed_stale() {
    // The staleness rule of the fork's renderNodeSection (#1474) under SPEC-codegraph-server rule 55, over golden
    // node/codex-memory-store's query shape: no line read from disk, and the file listed stale before the Index line.
    let repo = IndexedRepo::new("node-stale", FILES);
    std::fs::write(
        repo.root().join("src/commands/run.rs"),
        "// moved down\n\npub fn go(c: u8) -> u8 { c }\n",
    )
    .unwrap();
    let text = repo.text(
        "node",
        json!({"symbol": "go", "includeCode": true}),
    );
    assert!(
        text.contains("**Location:** src/commands/run.rs:1 — ⚠ as of the last index sync;"),
        "{text}"
    );
    assert!(!text.contains("moved down"), "{text}");
    assert!(!text.contains("```"), "{text}");
    assert!(
        text.contains("> ⚠ `src/commands/run.rs` changed on disk since this index, so its source is left out"),
        "{text}"
    );
    assert!(
        text.ends_with("\n\nStale: src/commands/run.rs\nIndex: no revision write 1"),
        "{text}"
    );
}

#[test]
fn rit_a_missing_symbol_is_not_found() {
    // No golden runs this query: the fork's not-found sentence, not in queries.tsv.
    let repo = repo();
    let text = repo.text("node", json!({"symbol": "zzzqqq"}));
    assert_eq!(text, "No symbol \"zzzqqq\" found in the index\n\nIndex: no revision write 1");
}

#[test]
fn rit_an_ambiguous_name_returns_every_definition() {
    // The ambiguous-name rule of the fork's handleNode (no golden: golden node/codex-memory-store.txt's name is
    // unique); both `start`s come whole with includeCode, and `file` pins one.
    let repo = repo();
    let listed = repo.text("node", json!({"symbol": "start"}));
    assert!(
        listed
            .starts_with("**2 definitions named \"start\"**\n\nRe-query with `includeCode: true`"),
        "{listed}"
    );
    assert!(
        listed.contains("- `start` (function) — src/commands/mod.rs:5"),
        "{listed}"
    );
    assert!(
        listed.contains("- `start` (function) — src/commands/run.rs:4"),
        "{listed}"
    );
    let whole = repo.text(
        "node",
        json!({"symbol": "start", "includeCode": true}),
    );
    assert!(
        whole.starts_with("**2 definitions named \"start\"**\nReturning 2 in full — pick the one you need (no Read required).\n\n"),
        "{whole}"
    );
    assert_eq!(whole.matches("\n\n---\n\n").count(), 1);
    let pinned = repo.text(
        "node",
        json!({"symbol": "start", "file": "run.rs"}),
    );
    assert_eq!(pinned, "**start** (function)\n\n**Location:** src/commands/run.rs:4\n**Signature:** `(c: u8) -> u8`\n\nIndex: no revision write 1");
}
