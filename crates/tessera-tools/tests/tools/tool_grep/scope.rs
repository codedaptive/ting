use super::*;

pub(super) fn rit_ignore_case_and_fixed_are_forwarded() {
    let repo = repo();
    let answer = text(
        &repo,
        &[],
        json!({"pattern":"needle.foo", "ignore_case":true, "fixed":true, "json":true}),
    );
    let result: Value = serde_json::from_str(&answer).unwrap();
    assert_eq!(result["totalHits"], 1);
    assert_eq!(result["groups"][0]["path"], "src/inside/a.ts");
}

pub(super) fn rit_in_scope_and_unknown_prefix_guidance() {
    let repo = repo();
    let answer = text(
        &repo,
        &[],
        json!({"pattern":"needle", "ignore_case":true, "in":"src/inside", "json":true}),
    );
    let result: Value = serde_json::from_str(&answer).unwrap();
    assert_eq!(result["filesSearched"], 1);
    assert_eq!(result["groups"][0]["path"], "src/inside/a.ts");
    let answer = text(&repo, &[], json!({"pattern":"needle", "in":"missing"}));
    assert!(
        answer.contains("nothing indexed under")
            && answer.contains("Pass a repo-relative path prefix")
            && answer.contains("omit `in`"),
        "{answer}"
    );
}

pub(super) fn rit_focus_reports_outside_hits_and_repo_scope_lifts_it() {
    let repo = repo();
    let answer = text(&repo, &["src/inside"], json!({"pattern":"needleXfoo"}));
    assert!(
        answer.starts_with("No results inside this session's focus (")
            && answer.contains("scope: \"repo\""),
        "{answer}"
    );
    let answer = text(
        &repo,
        &["src/inside"],
        json!({"pattern":"needleXfoo", "scope":"repo"}),
    );
    assert!(answer.contains("src/outside/b.ts"), "{answer}");
}

pub(super) fn rit_zero_hits_explain_the_index_was_searched() {
    let repo = repo();
    let answer = text(&repo, &[], json!({"pattern":"neverfound"}));
    assert!(
        answer.starts_with("no hits for \"neverfound\" in 2 indexed files.")
            && answer.contains("All indexed code was searched"),
        "{answer}"
    );
}

pub(super) fn rit_invalid_inputs_are_success_shaped_guidance() {
    let repo = repo();
    assert_eq!(
        text(&repo, &[], json!({"pattern":null})),
        "grep needs a `pattern` string (a regex, or a literal with fixed: true)."
    );
    assert_eq!(
        text(&repo, &[], json!({"pattern":"x", "strict":"yes"})),
        "strict must be true or false."
    );
    assert_eq!(text(&repo, &[], json!({"pattern":"(", "ignore_case":true})), "invalid pattern \"(\": Invalid regular expression: /(/i: Unterminated group. Fix the regex, or pass fixed: true to search for it literally.");
}

pub(super) fn rit_edited_indexed_file_is_a_stale_unattributed_group() {
    let repo = IndexedRepo::new("grep-edited", FILES);
    std::fs::write(
        repo.root().join("src/inside/a.ts"),
        "export function changed() { return 'newneedle'; }\n",
    )
    .unwrap();
    let answer = text(&repo, &[], json!({"pattern":"newneedle", "json":true}));
    let result: Value = serde_json::from_str(&answer).unwrap();
    assert_eq!(result["groups"][0]["stale"], true);
    assert!(result["groups"][0]["symbol"].is_null());
    assert_eq!(result["groups"][0]["path"], "src/inside/a.ts");
}
