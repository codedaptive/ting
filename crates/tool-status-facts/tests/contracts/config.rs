use project_fake::FakeProject;
use tool_status_facts::read_status_facts_with_measure;
use tool_protocol::ProjectHandle;

#[test]
fn rit_tools_status_changes_excludes_configured_folder_from_added_count() {
    let mut project = FakeProject::new("/tree");
    for (path, text) in [
        (source_data::PROJECT_CONFIG_FILENAME, r#"{"exclude":["generated/"]}"#),
        ("main.rs", "fn main() {}"),
        ("generated/output.rs", "fn output() {}"),
    ] {
        project.sources.insert(project.root.join(path), text, 1);
    }
    let facts = read_status_facts_with_measure(&project, |root, _, options| {
        let paths = project.sources().scan_directory(root, &options.scan);
        assert_eq!(paths, ["main.rs"]);
        Ok(Some(repo_state_freshness::PendingChangeCounts { added: paths.len(), ..Default::default() }))
    }).unwrap();
    assert_eq!(facts.changes.unwrap().added, 1);
}
