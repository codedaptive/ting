// codechi:test rit
use ::shared::Language;
use ::graph::graph::reader::GraphReader;

use ::tool_support::project::test_project::TestProject;

#[test]
fn rit_reads_the_projects_rows_and_its_store() {
    let files = [("a.rs", Language::Rust, 2), ("b.py", Language::Python, 1)];
    let project = TestProject::new("graph", &files, false);
    let opened = project.open();
    assert_eq!(opened.graph().all_files().len(), 2);
    assert_eq!(opened.graph().store().counts().unwrap().nodes, 3);
}
