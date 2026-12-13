//! File recognition, ambiguity and anchored lines in explore queries.
use search_paths::*;

fn extract(query: &str, options: QueryPathOptions<'_>) -> QueryPathExtraction {
    let paths = [
        "src/routes/[id]/+page.svelte",
        "lib/task-runner.ts",
        "a/view.ts",
        "b/view.ts",
        "scripts/pre-commit",
    ]
    .map(String::from);
    extract_query_paths(query, &paths, &options)
}

#[test]
fn indexed_spans_are_removed_once_in_appearance_order() {
    let out = extract(
        "compare src/routes/[id]/+page.svelte and task-runner.ts lib/task-runner.ts",
        Default::default(),
    );
    assert_eq!(
        out.pinned_files,
        ["src/routes/[id]/+page.svelte", "lib/task-runner.ts"]
    );
    assert_eq!(out.stripped_query, "compare and");
}

#[test]
fn kebab_stems_resolve_but_unmatched_prose_survives_verbatim() {
    let out = extract("why task-runner fails", Default::default());
    assert_eq!(out.pinned_files, ["lib/task-runner.ts"]);
    assert_eq!(out.stripped_query, "why fails");
    let q = "  non-blocking  and/or gen_server:call/2  ";
    assert_eq!(extract(q, Default::default()).stripped_query, q);
}

#[test]
fn explicit_paths_get_first_choice_of_the_pin_budget() {
    let opts = QueryPathOptions {
        max_pins: Some(1),
        ..Default::default()
    };
    let out = extract("task-runner then scripts/pre-commit", opts);
    assert_eq!(out.pinned_files, ["scripts/pre-commit"]);
    assert_eq!(out.stripped_query, "task-runner then");
}

#[test]
fn missing_and_over_budget_paths_are_reported_up_to_four() {
    let opts = QueryPathOptions {
        max_matches_per_span: Some(1),
        ..Default::default()
    };
    let out = extract("read view.ts src/a.rs src/b.rs src/c.rs src/d.rs", opts);
    assert!(out.pinned_files.is_empty());
    assert_eq!(
        out.unresolved_path_spans,
        ["view.ts", "src/a.rs", "src/b.rs", "src/c.rs"]
    );
    assert_eq!(out.stripped_query, "read");
}

#[test]
fn dotless_missing_paths_need_disk_evidence() {
    let q = "why scripts/deploy and/or retries";
    assert_eq!(extract(q, Default::default()).stripped_query, q);
    let opts = QueryPathOptions {
        exists_on_disk: Some(&|p| p == "scripts/deploy"),
        ..Default::default()
    };
    let out = extract(q, opts);
    assert_eq!(out.unresolved_path_spans, ["scripts/deploy"]);
    assert_eq!(out.stripped_query, "why and/or retries");
}

#[test]
fn named_symbols_narrow_before_the_cap_and_expose_set_aside_files() {
    let lookup = |name: &str| {
        assert_eq!(name, "RenderView");
        vec!["b/view.ts".into()]
    };
    let opts = QueryPathOptions {
        max_matches_per_span: Some(1),
        symbol_files: Some(&lookup),
        ..Default::default()
    };
    let out = extract("view.ts:9 RenderView", opts);
    assert_eq!(out.pinned_files, ["b/view.ts"]);
    assert_eq!(
        out.set_aside_matches,
        [QuerySetAsideMatch {
            span: "view.ts".into(),
            files: vec!["a/view.ts".into()]
        }]
    );
    assert_eq!(
        out.line_anchors,
        [QueryLineAnchor {
            file: "b/view.ts".into(),
            start: 9,
            end: 9
        }]
    );
}

#[test]
fn multiple_matches_have_no_anchor_and_unique_paths_need_no_lookup() {
    let out = extract("view.ts:42", Default::default());
    assert_eq!(out.pinned_files, ["a/view.ts", "b/view.ts"]);
    assert!(out.line_anchors.is_empty());
    let opts = QueryPathOptions {
        symbol_files: Some(&|_| panic!("unambiguous path")),
        ..Default::default()
    };
    assert_eq!(
        extract("a/view.ts RenderView", opts).pinned_files,
        ["a/view.ts"]
    );
}

#[test]
fn suffixes_and_prose_ranges_bind_to_their_files_and_deduplicate() {
    let out = extract(
        "a/view.ts#L10-L20 a/view.ts:10-20 and b/view.ts lines 40-30",
        Default::default(),
    );
    assert_eq!(out.stripped_query, "and");
    assert_eq!(
        out.line_anchors,
        [
            QueryLineAnchor {
                file: "a/view.ts".into(),
                start: 10,
                end: 20
            },
            QueryLineAnchor {
                file: "b/view.ts".into(),
                start: 30,
                end: 40
            }
        ]
    );
}
