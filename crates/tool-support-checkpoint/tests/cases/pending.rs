use tool_protocol::ProjectHandle;
use tool_support_checkpoint::measure_pending;
use tool_support_project::test_project::TestProject;
#[test]
fn measurement_counts_unexcluded_pending_files_and_propagates_failure() {
    let fixture = TestProject::new("measurement", &[], false);
    let root = fixture.root();
    std::fs::write(root.join(source_data::PROJECT_CONFIG_FILENAME), r#"{"exclude":["gen/**"]}"#).unwrap();
    std::fs::create_dir(root.join("gen")).unwrap();
    std::fs::write(root.join("gen/code.rs"), "fn hidden() {}").unwrap();
    std::fs::write(root.join("visible.rs"), "fn visible() {}").unwrap();
    let p = fixture.open();
    assert_eq!(measure_pending(&p), Some(1));
    let db = rusqlite::Connection::open(p.db_path()).unwrap();
    db.execute("DROP TABLE files", []).unwrap();
    assert_eq!(measure_pending(&p), None);
}
