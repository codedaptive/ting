#[cfg(unix)]
use std::os::unix::fs::symlink;
use tool_support_grep::{search_index_text, GrepOptions};
use tool_support_hits::GrepError;

#[test]
fn scope_is_segment_aware_and_scope_check_precedes_focus() {
    let (_dir, p) = crate::indexed("grep-scope", &["src/a", "src/ab"]);
    let opts = GrepOptions {
        in_prefix: Some("src/a".into()),
        focus: Some(vec!["elsewhere".into()]),
        ..Default::default()
    };
    let result = search_index_text(&p, "hit", &opts).unwrap();
    assert_eq!(result.files_searched, 0);
    assert!(result.hits.is_empty());
    let opts = GrepOptions { in_prefix: Some("src/abc".into()), ..Default::default() };
    match search_index_text(&p, "hit", &opts) {
        Err(GrepError::Scope(message)) => {
            assert_eq!(message, "nothing indexed under \"src/abc/\" (or any path prefix)")
        }
        _ => panic!("expected Scope"),
    }
}

#[test]
fn invalid_pattern_is_v8_error_before_the_search_and_fixed_is_literal() {
    let (_dir, p) = crate::indexed("grep-pattern", &["a"]);
    std::fs::write(p.root.join("a"), "(\n").unwrap();
    let opts = GrepOptions { ignore_case: true, ..Default::default() };
    match search_index_text(&p, "(", &opts) {
        Err(GrepError::Pattern(message)) => {
            assert_eq!(message, "Invalid regular expression: /(/i: Unterminated group")
        }
        _ => panic!("expected Pattern"),
    }
    let result = search_index_text(&p, "(", &GrepOptions { fixed: true, ..Default::default() }).unwrap();
    assert_eq!(result.hits.len(), 1);
}

#[test]
fn focus_cap_case_and_utf16_column_apply_to_real_search() {
    let (_dir, p) = crate::indexed("grep-hits", &["src/a", "src/b", "other"]);
    std::fs::create_dir_all(p.root.join("src")).unwrap();
    std::fs::write(p.root.join("src/a"), "é😀Needle\nneedle\n").unwrap();
    std::fs::write(p.root.join("src/b"), "NEEDLE\n").unwrap();
    std::fs::write(p.root.join("other"), "needle\n").unwrap();
    let opts =
        GrepOptions { focus: Some(vec!["src".into()]), ignore_case: true, max_hits: 1, ..Default::default() };
    let result = search_index_text(&p, "needle", &opts).unwrap();
    assert_eq!(result.files_searched, 2);
    assert_eq!(result.hits.len(), 1);
    assert_eq!(result.hits[0].path, "src/a");
    assert_eq!(result.hits[0].column, Some(3));
    assert_eq!(result.truncated.hits, 2);
    assert_eq!(result.truncated.files, 0);
    let empty = search_index_text(&p, "needle", &GrepOptions { focus: Some(vec![]), ..Default::default() })
        .unwrap();
    assert_eq!(empty.files_searched, 0);
    assert!(empty.hits.is_empty());
}

#[test]
fn scoped_directory_excludes_a_matching_sibling_with_the_same_prefix() {
    let (_dir, p) = crate::indexed("grep-scope-segments", &["src/a/x", "src/ab/y"]);
    std::fs::create_dir_all(p.root.join("src/a")).unwrap();
    std::fs::create_dir_all(p.root.join("src/ab")).unwrap();
    std::fs::write(p.root.join("src/a/x"), "needle\n").unwrap();
    std::fs::write(p.root.join("src/ab/y"), "needle\n").unwrap();
    let opts = GrepOptions { in_prefix: Some("src/a".into()), ..Default::default() };
    let result = search_index_text(&p, "needle", &opts).unwrap();
    assert_eq!(result.files_searched, 1);
    assert_eq!(result.hits.len(), 1);
    assert_eq!(result.hits[0].path, "src/a/x");
}

#[test]
fn scoped_prefix_also_matches_an_indexed_file_at_the_exact_path() {
    let (_dir, p) = crate::indexed("grep-scope-exact", &["src/a", "src/ab/y"]);
    std::fs::create_dir_all(p.root.join("src/ab")).unwrap();
    std::fs::write(p.root.join("src/a"), "needle\n").unwrap();
    std::fs::write(p.root.join("src/ab/y"), "needle\n").unwrap();
    let opts = GrepOptions { in_prefix: Some("src/a".into()), ..Default::default() };
    let result = search_index_text(&p, "needle", &opts).unwrap();
    assert_eq!(result.files_searched, 1);
    assert_eq!(result.hits.len(), 1);
    assert_eq!(result.hits[0].path, "src/a");
}

#[path = "search_index_text_unreadable.rs"]
mod unreadable;
