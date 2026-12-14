use tool_protocol::ProjectHandle;
use tool_explore_retrieval::find_relevant_context;
use tool_support_project::test_project::TestProject;
#[test]
fn dominant_file_read_errors_reach_the_caller() {
    let fixture = TestProject::new("dominant-error", &[], false);
    let project = fixture.open();
    let db = rusqlite::Connection::open(project.db_path()).unwrap();
    db.execute("DROP TABLE edges", []).unwrap();
    assert!(find_relevant_context(&project, "core", &Default::default()).is_err());
}
