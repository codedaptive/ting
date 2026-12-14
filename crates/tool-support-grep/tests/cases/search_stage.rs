use tool_support_grep::{search_stage, GrepOptions};

#[test]
fn stage_returns_ranks_for_focused_files_even_when_none_are_readable() {
    let (_dir, p) = crate::indexed("grep-stage", &["b", "a"]);
    let (raw, ranks) = search_stage(&p, "needle", &GrepOptions::default()).unwrap();
    assert_eq!(raw.files_searched, 2);
    assert_eq!(raw.truncated.files, 2);
    assert!(raw.hits.is_empty());
    assert!(ranks["a"] < ranks["b"]);
}
