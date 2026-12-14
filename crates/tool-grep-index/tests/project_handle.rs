use project_fake::FakeProject;

#[test]
fn empty_index_has_no_groups() {
    let project = FakeProject::new("/fixture");
    let result = tool_grep_index::grep_index(&project, "token", &Default::default()).unwrap();
    assert_eq!((result.total_hits, result.files_searched), (0, 0));
    assert!(result.groups.is_empty());
}
