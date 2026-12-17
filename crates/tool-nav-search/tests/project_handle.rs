use graph_data::StoreBatch;
use project_fake::FakeProject;

#[test]
fn kind_filter_selects_the_seeded_definition() {
    let nodes = [search_api::contracts::definition()];
    let rows = StoreBatch { nodes: &nodes, ..Default::default() };
    let project = FakeProject::with_rows("/fixture", &rows).unwrap();
    use tool_nav_search::search::search_hits;
    assert_eq!(search_hits(&project, "parseWidget", Some("function"), 1).unwrap()[0].node, nodes[0]);
    assert!(search_hits(&project, "parseWidget", Some("class"), 1).unwrap().is_empty());
}
