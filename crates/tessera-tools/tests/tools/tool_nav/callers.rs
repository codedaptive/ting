use super::*;

pub(super) fn rit_callers_list_the_calling_functions() {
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

pub(super) fn rit_callers_of_a_shared_name_are_per_definition_and_file_narrows() {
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

pub(super) fn rit_callees_list_what_the_symbol_calls() {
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
