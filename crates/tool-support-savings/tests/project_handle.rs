use project_fake::FakeProject;

#[test]
fn unsettled_reads_never_credit_files() {
    let project = FakeProject::new("/fixture");
    let read = store_types::StateRead::Unsettled { states: vec![] };
    let paths = tool_support_savings::settled_files(&project, &read, |_, _| panic!("no settled rows"));
    assert!(paths.is_empty());
}
