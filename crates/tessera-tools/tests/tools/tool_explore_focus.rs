//! Explore's session focus: a call keeps the session's focus unless it widens it, and a focus that leaves nothing is
//! the success sentence that names the focus, never a not-found error.
use serde_json::json;

use super::indexed_repo::IndexedRepo;
use super::tool_explore_calls::{explore_focused, focused_call};

const INSIDE: &str = "export function targetFlow() { return 1; }\n";
const OUTSIDE: &str = "export function targetFlow() { return 2; }\n";

fn rit_a_focus_that_leaves_nothing_is_the_success_sentence_that_names_the_focus() {
    let repo = IndexedRepo::new("explore-focus-empty", &[("src/inside/a.ts", INSIDE)]);
    let result = focused_call(&repo, &["src/none"], json!({"query":"targetFlow"}));
    assert!(!result.is_error, "{}", result.content[0].text);
    let t = &result.content[0].text;
    assert!(
        t.starts_with("No results inside this session's focus (") && t.contains("src/none"),
        "{t}"
    );
    assert!(
        t.contains("Pass scope: \"repo\" to search the whole repository."),
        "{t}"
    );
    assert!(!t.contains("No relevant code found"), "{t}");
}

fn rit_scope_focus_keeps_the_session_focus() {
    let repo = IndexedRepo::new(
        "explore-scope-focus",
        &[("src/inside/a.ts", INSIDE), ("src/outside/b.ts", OUTSIDE)],
    );
    let t = explore_focused(
        &repo,
        &["src/inside"],
        json!({"query":"targetFlow","scope":"focus"}),
    );
    assert!(t.contains("src/inside/a.ts"), "{t}");
    assert!(!t.contains("src/outside/b.ts"), "{t}");
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    scenarios!(cases;
        rit_a_focus_that_leaves_nothing_is_the_success_sentence_that_names_the_focus,
        rit_scope_focus_keeps_the_session_focus,
    );
}
