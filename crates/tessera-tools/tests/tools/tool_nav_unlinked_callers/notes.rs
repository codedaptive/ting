use super::*;

pub(super) fn rit_unlinked_callers_note_follows_several_definitions_without_callers() {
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

pub(super) fn rit_unlinked_callers_note_follows_a_single_definition_without_callers() {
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

pub(super) fn rit_unlinked_callers_note_lists_exact_name_references_once() {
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

pub(super) fn rit_unlinked_callers_no_note_without_failed_references_of_the_name() {
    let text = shared_repo().text("callers", json!({"symbol": "lonely"}));
    assert_eq!(text, "No callers found in the index for \"lonely\"\n\nComplete.\nIndex: no revision write 1");
}

pub(super) fn rit_unlinked_callers_callees_carry_no_note() {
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
