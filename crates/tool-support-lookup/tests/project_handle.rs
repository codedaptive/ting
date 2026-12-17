use graph_data::StoreBatch;
use project_fake::FakeProject;

#[test]
fn exact_name_finds_the_seeded_definition() {
    let nodes = [search_api::contracts::definition()];
    let rows = StoreBatch { nodes: &nodes, ..Default::default() };
    let project = FakeProject::with_rows("/fixture", &rows).unwrap();
    let matches = tool_support_lookup::find_symbol_matches(&project, "parseWidget");
    assert_eq!(matches, nodes);
}
