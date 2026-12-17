use graph_data::StoreBatch;
use project_fake::FakeProject;

#[test]
fn suggestions_use_the_project_search() {
    let nodes = [search_api::contracts::definition()];
    let rows = StoreBatch { nodes: &nodes, ..Default::default() };
    let project = FakeProject::with_rows("/fixture", &rows).unwrap();
    let names = cli_nav_answers::suggested_names(&project, "widget").unwrap();
    assert_eq!(names, ["parseWidget"]);
}
