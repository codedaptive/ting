use tool_status_facts::read_status_facts;
use tool_support::project::test_project::TestProject;

#[test]
fn rit_tools_status_changes_excludes_configured_folder_from_added_count() {
    let project = TestProject::new("status-changes-scan-config", &[], false);
    std::fs::write(
        project.root().join(::source_files::PROJECT_CONFIG_FILENAME),
        r#"{"exclude":["generated/"]}"#,
    )
    .unwrap();
    std::fs::create_dir_all(project.root().join("generated")).unwrap();
    std::fs::write(project.root().join("main.rs"), "fn main() {}\n").unwrap();
    std::fs::write(project.root().join("generated/output.rs"), "fn output() {}\n").unwrap();

    let opened = project.open();
    let changes = read_status_facts(&opened)
        .unwrap()
        .changes
        .expect("measurement returns counts");
    assert_eq!(changes.added, 1);
}
