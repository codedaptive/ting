//! Expected status fields and answers for every registered command.

pub(super) const SEPARATELY_CHECKED_COMMAND: &str = "status";
/// Tools whose command name is not the tool name.
pub(super) const TOOL_ALIASES: &[(&str, &str)] = &[("search", "query")];

/// The fixture holds `Repo`'s `src/app/a.ts` (one exported constant) and `src/a.rs`: two file nodes, five Rust
/// functions, one trait, one struct and the constant make 10 nodes, with 13 edges.
pub(super) const STATUS_TEXT: &str = concat!(
    "\nTing Status\n\nProject: <path>\n\nIndex Statistics:\n",
    "  Files:     2\n  Nodes:     10\n  Edges:     13\n  DB Size:   <N> MB\n",
    "  Backend:   PersistenceKit (SQLite) — full WAL + search sidecar\n  Journal:   wal\n\n",
    "Nodes by Kind:\n  <kinds>\n\nFiles by Language:\n  rust            1\n  typescript      1\n\n",
    "[OK] Index is up to date\n\n",
    "Index: <head> write <N>\n",
);
/// The text's kind rows, largest count first and ties in name order; the TypeScript `const` is a `constant`.
pub(super) const KIND_ROWS: &[&str] = &[
    "  function        5",
    "  file            2",
    "  constant        1",
    "  struct          1",
    "  trait           1",
];
/// Every per-language and per-kind object is in name order, as the store and `read_status_facts` sort them.
pub(super) const STATUS_JSON: &str = concat!(
    r#"{"initialized":true,"version":"<version>","projectPath":"<path>","indexPath":"<path>","lastIndexed":"<ts>","#,
    r#""fileCount":2,"nodeCount":10,"edgeCount":13,"dbSizeBytes":"<N>","walSizeBytes":"<N>","#,
    r#""backend":"PersistenceKit (SQLite) — full WAL + search sidecar","journalMode":"wal","#,
    r#""nodesByKind":{"constant":1,"file":2,"function":5,"struct":1,"trait":1},"#,
    r#""languages":["rust","typescript"],"filesByLanguage":{"rust":1,"typescript":1},"#,
    r#""parsedFilesByLanguage":{"rust":1,"typescript":1},"unparsedLanguages":[],"#,
    r#""pendingChanges":{"added":0,"modified":0,"removed":0},"worktreeMismatch":null,"rebuildInProgress":false,"#,
    r#""index":{"builtWithVersion":"<version>","builtWithExtractionVersion":"<extraction>","#,
    r#""currentExtractionVersion":"<extraction>","reindexRecommended":false,"frameworksChangedSinceIndex":null,"#,
    r#""state":"complete","pendingRefs":0,"filesNeedingReindex":0,"filesWithParseErrors":0},"#,
    r#""indexState":[{"folder":"<path>","revision":"<head>","writes":"<N>"}]}"#,
);

/// The first commit the test adds, to `src/a.rs` beside `Repo`'s `a.ts`: a call (`alpha` -> `beta`), a trait with
/// one implementation and a call cycle.
pub(super) const FIRST: &str = "pub fn alpha() { beta(); }\npub fn beta() {}\npub trait Shape {}\npub struct Square;\n\
impl Shape for Square {}\npub fn ping() { pong(); }\npub fn pong() { ping(); }\n";
/// The second commit adds `gamma`, which calls `beta` and which nothing calls: blast's seed and orphans' finding.
pub(super) const SECOND: &str = "pub fn gamma() { beta(); }\n";

/// Each command with its arguments and a token in stdout that only the server's answer has: for the reading
/// commands, one read from the fixture's index, or for the Xiu commands words only the server's answer carries: an id
/// line such as `src/a.rs::alpha`, which the CLI, holding only the bare name, cannot make; `imports`' `No import
/// statements found in src/a.rs`; `module-path`'s not_found words (the fixture has no crate root). For
/// `prompt-hook`, its injected context; for `changed`, its `accepted` key, whose list is parsed and must be
/// `["src/a.rs"]` (`accepts_a_rs`), since the spec fixes no print style for it; for `parse-check`, its check of
/// empty stdin. `checkpoint`'s token is `head=` followed by the fixture's HEAD, added where the rows are checked.
/// The sandboxed `init` and `uninit` checks run on a second fixture, schemaless `init` on a third; `index` runs on
/// the first, after `sync`.
pub(super) const ROWS: &[(&[&str], &str)] = &[
    (&["query", "alpha"], "src/a.rs:1"),
    (&["callers", "beta"], "gamma"),
    (&["callees", "alpha"], "beta"),
    (&["impact", "beta"], "gamma"),
    (&["files"], "a.rs"),
    (&["blast", "--base", "HEAD~1"], "gamma"),
    (&["checkpoint"], "head="),
    (&["implementations", "Shape"], "Square"),
    (&["cycles"], "No circular imports found"),
    (&["context", "alpha"], "pub fn alpha()"),
    (&["affected", "src/a.rs"], "No test files reached"),
    (&["grep", "beta"], "src/a.rs:L2"),
    (&["orphans", "--base", "HEAD~1"], "gamma"),
    (&["symbol", "alpha", "--json"], "pub fn alpha()"),
    (&["symbols-in", "src/a.rs", "--json"], "alpha"),
    (&["parse-check", "src/a.rs", "--json"], "\"parses\":true"),
    (&["references", "alpha"], "src/a.rs::alpha"),
    (&["reachable", "beta"], "src/a.rs::gamma"),
    (&["orphaned-by", "gamma"], "src/a.rs::gamma"),
    (&["module-path", "src/a.rs", "rust"], "src/a.rs has no rust module path"),
    (&["imports", "src/a.rs"], "No import statements found in src/a.rs"),
    (&["inline-check", "alpha"], "src/a.rs::alpha"),
    (&["node", "alpha"], "pub fn alpha()"),
    (&["node", "-f", "src/a.rs", "--symbols-only", "--json"], "gamma"),
    (&["explore", "alpha"], "pub fn alpha()"),
    (&["refactor-candidates", "--unit", "src/app", "--json"], "not supported for typescript yet"),
    (&["suspects"], "No suspect call edges."),
    (&["prompt-hook"], "<ccting_context"),
    // Last: `changed` has the server re-read the file, so no row after it reads an index it moved.
    (&["changed", "src/a.rs", "--json"], "\"accepted\""),
];
