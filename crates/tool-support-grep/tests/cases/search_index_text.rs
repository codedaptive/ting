use shared::Language;
#[cfg(unix)]
use std::os::unix::fs::symlink;
use tool_support_grep::{search_index_text, GrepOptions};
use tool_support_hits::GrepError;
use tool_support_project::test_project::TestProject;

#[test]
fn scope_is_segment_aware_and_scope_check_precedes_focus() {
    let p = TestProject::new(
        "grep-scope",
        &[("src/a", Language::Typescript, 0), ("src/ab", Language::Typescript, 0)],
        false,
    );
    let opts = GrepOptions {
        in_prefix: Some("src/a".into()),
        focus: Some(vec!["elsewhere".into()]),
        ..Default::default()
    };
    let result = search_index_text(&p.open(), "hit", &opts).unwrap();
    assert_eq!(result.files_searched, 0);
    assert!(result.hits.is_empty());
    let opts = GrepOptions { in_prefix: Some("src/abc".into()), ..Default::default() };
    match search_index_text(&p.open(), "hit", &opts) {
        Err(GrepError::Scope(message)) => {
            assert_eq!(message, "nothing indexed under \"src/abc/\" (or any path prefix)")
        }
        _ => panic!("expected Scope"),
    }
}

#[test]
fn invalid_pattern_is_v8_error_before_the_search_and_fixed_is_literal() {
    let p = TestProject::new("grep-pattern", &[("a", Language::Typescript, 0)], false);
    std::fs::write(p.root().join("a"), "(\n").unwrap();
    let opts = GrepOptions { ignore_case: true, ..Default::default() };
    match search_index_text(&p.open(), "(", &opts) {
        Err(GrepError::Pattern(message)) => {
            assert_eq!(message, "Invalid regular expression: /(/i: Unterminated group")
        }
        _ => panic!("expected Pattern"),
    }
    let result = search_index_text(&p.open(), "(", &GrepOptions { fixed: true, ..Default::default() }).unwrap();
    assert_eq!(result.hits.len(), 1);
}

#[test]
fn focus_cap_case_and_utf16_column_apply_to_real_search() {
    let p = TestProject::new(
        "grep-hits",
        &[
            ("src/a", Language::Typescript, 0),
            ("src/b", Language::Typescript, 0),
            ("other", Language::Typescript, 0),
        ],
        false,
    );
    std::fs::create_dir_all(p.root().join("src")).unwrap();
    std::fs::write(p.root().join("src/a"), "é😀Needle\nneedle\n").unwrap();
    std::fs::write(p.root().join("src/b"), "NEEDLE\n").unwrap();
    std::fs::write(p.root().join("other"), "needle\n").unwrap();
    let opts =
        GrepOptions { focus: Some(vec!["src".into()]), ignore_case: true, max_hits: 1, ..Default::default() };
    let result = search_index_text(&p.open(), "needle", &opts).unwrap();
    assert_eq!(result.files_searched, 2);
    assert_eq!(result.hits.len(), 1);
    assert_eq!(result.hits[0].path, "src/a");
    assert_eq!(result.hits[0].column, Some(3));
    assert_eq!(result.truncated.hits, 2);
    assert_eq!(result.truncated.files, 0);
    let empty = search_index_text(&p.open(), "needle", &GrepOptions { focus: Some(vec![]), ..Default::default() })
        .unwrap();
    assert_eq!(empty.files_searched, 0);
    assert!(empty.hits.is_empty());
}

#[test]
fn scoped_directory_excludes_a_matching_sibling_with_the_same_prefix() {
    let p = TestProject::new(
        "grep-scope-segments",
        &[("src/a/x", Language::Typescript, 0), ("src/ab/y", Language::Typescript, 0)],
        false,
    );
    std::fs::create_dir_all(p.root().join("src/a")).unwrap();
    std::fs::create_dir_all(p.root().join("src/ab")).unwrap();
    std::fs::write(p.root().join("src/a/x"), "needle\n").unwrap();
    std::fs::write(p.root().join("src/ab/y"), "needle\n").unwrap();
    let opts = GrepOptions { in_prefix: Some("src/a".into()), ..Default::default() };
    let result = search_index_text(&p.open(), "needle", &opts).unwrap();
    assert_eq!(result.files_searched, 1);
    assert_eq!(result.hits.len(), 1);
    assert_eq!(result.hits[0].path, "src/a/x");
}

#[test]
fn scoped_prefix_also_matches_an_indexed_file_at_the_exact_path() {
    let p = TestProject::new(
        "grep-scope-exact",
        &[("src/a", Language::Typescript, 0), ("src/ab/y", Language::Typescript, 0)],
        false,
    );
    std::fs::create_dir_all(p.root().join("src/ab")).unwrap();
    std::fs::write(p.root().join("src/a"), "needle\n").unwrap();
    std::fs::write(p.root().join("src/ab/y"), "needle\n").unwrap();
    let opts = GrepOptions { in_prefix: Some("src/a".into()), ..Default::default() };
    let result = search_index_text(&p.open(), "needle", &opts).unwrap();
    assert_eq!(result.files_searched, 1);
    assert_eq!(result.hits.len(), 1);
    assert_eq!(result.hits[0].path, "src/a");
}

#[path = "search_index_text_unreadable.rs"]
mod unreadable;
