// codechi:test rit
//! `callers` over references the resolver could not link: a small Rust crate in the shape of ripgrep's
//! globset (`use self::Strategy::*;` and match arms `Literal(ref s) => s.is_match(x)`), indexed by sync's
//! `index_repo`. Its `s.is_match` calls end as failed references, so the callers answer names them in a note; a
//! failed read of those references fails the call.

use serde_json::json;

use ::store::location::database_path;

use crate::indexed_repo::IndexedRepo;

const LIB: &str = "pub enum Strategy {
    Literal(LiteralStrategy),
    Prefix(PrefixStrategy),
    Suffix(SuffixStrategy),
}

use self::Strategy::*;

pub struct LiteralStrategy;
impl LiteralStrategy {
    pub fn is_match(&self, x: &str) -> bool { x.is_empty() }
}
pub struct PrefixStrategy;
impl PrefixStrategy {
    pub fn is_match(&self, x: &str) -> bool { x.len() > 1 }
}
pub struct SuffixStrategy;
impl SuffixStrategy {
    pub fn is_match(&self, x: &str) -> bool { x.len() > 2 }
}

pub fn matches(strategy: &Strategy, x: &str) -> bool {
    match *strategy {
        Literal(ref s) => s.is_match(x),
        Prefix(ref s) => s.is_match(x),
        Suffix(ref s) => s.is_match(x),
    }
}

pub fn lonely() {}
";

/// A repository of its own, for a test that writes its store.
fn repo(label: &str) -> IndexedRepo {
    IndexedRepo::new(label, &[("src/lib.rs", LIB)])
}

/// The repository the read-only tests here share, indexed once.
fn shared_repo() -> &'static IndexedRepo {
    IndexedRepo::shared("unlinked", &[("src/lib.rs", LIB)])
}

#[test]
fn rit_unlinked_callers_fixture_leaves_failed_is_match_references() {
    let repo = shared_repo();
    let project = repo.project();
    let rows = project
        .graph()
        .store()
        .failed_references_named(&["is_match"])
        .unwrap();
    let sites: Vec<(&str, Option<&str>, u32)> = rows
        .iter()
        .map(|(r, _)| (r.reference_name.as_str(), r.file_path.as_deref(), r.line))
        .collect();
    assert_eq!(
        sites,
        [
            ("s.is_match", Some("src/lib.rs"), 24),
            ("s.is_match", Some("src/lib.rs"), 25),
            ("s.is_match", Some("src/lib.rs"), 26),
        ]
    );
}

#[test]
fn rit_unlinked_callers_note_follows_several_definitions_without_callers() {
    let text = shared_repo().text("callers", json!({"symbol": "is_match"}));
    assert_eq!(
        text,
        "**Callers of is_match — 3 distinct definitions (narrow with `file`)**\n\
         \n\
         **LiteralStrategy::is_match** (method) — src/lib.rs:11\n\
         - (no callers found in the index)\n\
         \n\
         **PrefixStrategy::is_match** (method) — src/lib.rs:15\n\
         - (no callers found in the index)\n\
         \n\
         **SuffixStrategy::is_match** (method) — src/lib.rs:19\n\
         - (no callers found in the index)\n\
         \n\
         > 3 references named \"is_match\" were not linked to any definition; callers may be among them:\n\
         > - src/lib.rs:24\n\
         > - src/lib.rs:25\n\
         > - src/lib.rs:26\n\
         \n\
         May be missing edges: 3 unresolved references named is_match\nIndex: no revision write 1"
    );
}

#[test]
fn rit_unlinked_callers_note_follows_a_single_definition_without_callers() {
    let text = shared_repo().text(
        "callers",
        json!({"symbol": "LiteralStrategy::is_match"}),
    );
    assert_eq!(
        text,
        "No callers found in the index for \"LiteralStrategy::is_match\"\n\
         \n\
         > 3 references named \"is_match\" were not linked to any definition; callers may be among them:\n\
         > - src/lib.rs:24\n\
         > - src/lib.rs:25\n\
         > - src/lib.rs:26\n\
         \n\
         May be missing edges: 3 unresolved references named is_match\nIndex: no revision write 1"
    );
}

#[test]
fn rit_unlinked_callers_note_lists_exact_name_references_once() {
    let expected = "No callers found in the index for \"LiteralStrategy::is_match\"\n\
         \n\
         > 3 references named \"is_match\" were not linked to any definition; callers may be among them:\n\
         > - src/lib.rs:24\n\
         > - src/lib.rs:25\n\
         > - src/lib.rs:26\n\
         \n\
         May be missing edges: 3 unresolved references named is_match\nIndex: no revision write 1";
    let cases = [
        (
            "exact-name-only",
            "UPDATE unresolved_refs SET reference_name='is_match', name_tail='' WHERE status='failed' AND line=24",
        ),
        (
            "both-reads",
            "UPDATE unresolved_refs SET reference_name='is_match' WHERE status='failed' AND line=25",
        ),
    ];
    let mut failures = Vec::new();
    for (label, update) in cases {
        let repo = repo(label);
        let conn = rusqlite::Connection::open(database_path(repo.root())).unwrap();
        assert_eq!(conn.execute(update, []).unwrap(), 1, "{label}");
        let text = repo.text(
            "callers",
            json!({"symbol": "LiteralStrategy::is_match"}),
        );
        if text != expected {
            failures.push(format!("{label}: expected {expected:?}, got {text:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn rit_unlinked_callers_no_note_without_failed_references_of_the_name() {
    let text = shared_repo().text("callers", json!({"symbol": "lonely"}));
    assert_eq!(text, "No callers found in the index for \"lonely\"\n\nComplete.\nIndex: no revision write 1");
}

#[test]
fn rit_unlinked_callers_callees_carry_no_note() {
    let text = shared_repo().text("callees", json!({"symbol": "is_match"}));
    assert_eq!(
        text,
        "**Callees of is_match — 3 distinct definitions (narrow with `file`)**\n\
         \n\
         **LiteralStrategy::is_match** (method) — src/lib.rs:11\n\
         - (no callees)\n\
         \n\
         **PrefixStrategy::is_match** (method) — src/lib.rs:15\n\
         - (no callees)\n\
         \n\
         **SuffixStrategy::is_match** (method) — src/lib.rs:19\n\
         - (no callees)\n\nIndex: no revision write 1"
    );
}

#[test]
fn rit_unlinked_callers_a_failed_read_of_the_references_fails_the_call() {
    let repo = repo("unlinked-read-error");
    let conn = rusqlite::Connection::open(database_path(repo.root())).unwrap();
    let changed = conn
        .execute(
            "UPDATE unresolved_refs SET reference_kind = 'invalid_kind' WHERE status = 'failed' AND name_tail = 'is_match'",
            [],
        )
        .unwrap();
    assert_eq!(changed, 3);
    let result = repo.call(
        "callers",
        json!({"symbol": "LiteralStrategy::is_match"}),
    );
    let text = &result.content[0].text;
    assert!(result.is_error, "{text}");
    assert!(text.starts_with("Error: Tool execution failed: "), "{text}");
    let other = repo.text("callers", json!({"symbol": "lonely"}));
    assert_eq!(other, "No callers found in the index for \"lonely\"\n\nComplete.\nIndex: no revision write 1");
}
