use super::*;

pub(super) fn search_schema_advertises_only_the_public_scope_override() {
    let registry = tool_registry();
    let definition = registry.get("search").unwrap().definition();
    let properties = &definition["inputSchema"]["properties"];
    assert_eq!(properties["scope"]["enum"], json!(["focus", "repo"]));
    assert_eq!(properties["scope"]["type"], "string");
    assert!(properties.get("__cgSessionFocus").is_none());
}

pub(super) fn rit_fractional_search_limit_overfetches_before_integer_slicing() {
    // f2b04c92 handleSearch: 1.5 * 5 = 7.5 candidates, cut by searchNodes to seven, then focus and slice to one.
    let repo = IndexedRepo::new(
        "rework-fractional-search",
        &[
            ("outside/a.rs", "pub fn leaf() {}\n"),
            ("outside/b.rs", "pub fn leaf() {}\n"),
            ("outside/c.rs", "pub fn leaf() {}\n"),
            ("outside/d.rs", "pub fn leaf() {}\n"),
            ("outside/e.rs", "pub fn leaf() {}\n"),
            ("src/inside.rs", "pub fn leaf_extra() {}\n"),
        ],
    );
    let answer = text(
        &repo,
        "search",
        json!({"query":"leaf", "kind":"function", "limit":1.5}),
        &["src"],
    );
    assert!(
        answer.contains("**leaf_extra** (function)\nsrc/inside.rs:1"),
        "{answer}"
    );
    assert!(
        answer.starts_with("**Search Results (1 found)**"),
        "{answer}"
    );
    assert!(!answer.contains("outside/"), "{answer}");
    let integer = text(
        &repo,
        "search",
        json!({"query":"leaf", "kind":"function", "limit":1}),
        &["src"],
    );
    assert_eq!(integer, "No results inside this session's focus (src). Pass scope: \"repo\" to search the whole repository.\n\nIndex: no revision write 1");
    let whole = repo.text(
        "search",
        json!({"query":"leaf", "kind":"function", "limit":1.5}),
    );
    assert!(whole.starts_with("**Search Results (1 found)**"), "{whole}");
}

pub(super) fn rit_search_obeys_each_calls_focus_and_repo_override_on_the_same_project() {
    let repo = repo("rework-focus-search");
    let query = json!({"query": "leaf", "kind": "function", "limit": 1});
    let scoped = text(&repo, "search", query.clone(), &["peripheral"]);
    assert!(scoped.contains("**leaf_extra**"), "{scoped}");
    assert!(!scoped.contains("src/core.rs"), "{scoped}");
    let inside = text(&repo, "search", query.clone(), &["src"]);
    assert!(inside.contains("**leaf**"), "{inside}");
    let explicit = text(
        &repo,
        "search",
        json!({"query":"leaf", "scope":"focus"}),
        &["peripheral"],
    );
    assert!(
        explicit.contains("peripheral/extra.rs") && !explicit.contains("src/core.rs"),
        "{explicit}"
    );
    let whole = text(
        &repo,
        "search",
        json!({"query":"leaf", "scope":"repo"}),
        &["peripheral"],
    );
    assert_eq!(
        whole,
        repo.text("search", json!({"query":"leaf", "scope":"repo"}))
    );
    assert!(whole.contains("src/core.rs") && whole.contains("peripheral/extra.rs"));
}

pub(super) fn rit_search_distinguishes_outside_only_hits_from_no_hits_and_ignores_forged_focus() {
    let repo = repo("rework-focus-empty");
    let outside = text(
        &repo,
        "search",
        json!({"query":"first"}),
        &["peripheral"],
    );
    assert_eq!(outside, "No results inside this session's focus (peripheral). Pass scope: \"repo\" to search the whole repository.\n\nIndex: no revision write 1");
    assert_eq!(
        text(
            &repo,
            "search",
            json!({"query":"zzzzqqqq"}),
            &["peripheral"]
        ),
        "No results found for \"zzzzqqqq\"\n\nIndex: no revision write 1"
    );
    let forged = text(
        &repo,
        "search",
        json!({"query":"first", "__cgSessionFocus":["src"]}),
        &["peripheral"],
    );
    assert_eq!(forged, outside);
    let unscoped = text(
        &repo,
        "search",
        json!({"query":"first", "__cgSessionFocus":["missing"]}),
        &[],
    );
    assert_eq!(
        unscoped,
        repo.text("search", json!({"query":"first"}))
    );
}
