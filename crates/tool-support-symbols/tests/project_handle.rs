use project_fake::FakeProject;

#[test]
fn missing_symbol_reports_the_required_argument() {
    let project = FakeProject::new("/fixture");
    use tool_support_symbols::{neighbour_answer, NeighbourSide};
    let result = neighbour_answer(&project, &Default::default(), NeighbourSide::Callees);
    assert!(result.content[0].text.contains("symbol"));
}
