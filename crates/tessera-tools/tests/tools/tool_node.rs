//! `node` end to end: a small Rust repository indexed by sync's `index_repo`, called through the tools'
//! `Tool` as the server calls it. The answers follow the fork's MCP form (`handleNode`, `handleFileView` in tools.ts
//! at f2b04c92, with `formatTrail` at 4fdda779). Some tests name a parity golden whose query shape they use
//! (`crates/tessera/tests/parity/queries.tsv`).

use serde_json::json;
use ::graph_reader::GraphReader;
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

mod file_view;
use file_view::*;

fn rit_a_missing_symbol_is_not_found() {
    // No golden runs this query: the fork's not-found sentence, not in queries.tsv.
    let repo = repo();
    let text = repo.text("node", json!({"symbol": "zzzqqq"}));
    assert_eq!(text, "No symbol \"zzzqqq\" found in the index\n\nIndex: no revision write 1");
}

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

pub(crate) fn cases(cases: &mut crate::Cases) {
    scenarios!(cases;
        rit_a_symbol_in_a_file_is_its_place_source_and_trail,
        rit_a_file_alone_is_read_with_its_blast_radius,
        rit_symbols_only_is_the_files_symbol_map,
        rit_a_changed_file_shows_no_source_and_is_listed_stale,
        rit_a_missing_symbol_is_not_found,
        rit_an_ambiguous_name_returns_every_definition,
    );
}
