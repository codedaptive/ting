use project_fake::FakeProject;

#[test]
fn empty_index_searches_no_files() {
    let project = FakeProject::new("/fixture");
    let (raw, ranks) = tool_support_grep::search_stage(&project, "token", &Default::default()).unwrap();
    assert_eq!(raw.files_searched, 0);
    assert!(raw.hits.is_empty() && ranks.is_empty());
}
