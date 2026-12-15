use project_fake::FakeProject;

#[test]
fn an_unscoped_tool_needs_no_coverage() {
    let project = FakeProject::new("/fixture");
    use tool_protocol::CliIndexGate;
    let gate = cli_host_forms::ToolFormIndexGate(|_, _| panic!("unscoped tool"));
    assert!(!gate.uncovered("search", &project.root, &project.root, None, &project_fake::Table::default()));
}
