use project_fake::FakeProject;

#[test]
fn no_definition_or_id_needs_no_catch_up() {
    let project = FakeProject::new("/fixture");
    assert!(!tool_support_xiu::behind(&project, &[], None));
}

#[test]
fn scope_uses_project_sources_for_existing_and_missing_files() {
    let mut project = FakeProject::new("/memory");
    project.sources.insert(project.root.join(source_data::PROJECT_CONFIG_FILENAME),
        r#"{"exclude":["gen/**"]}"#, 100);
    for path in ["src/held.rs", "gen/held.rs", "file.txt"] {
        project.sources.insert(project.root.join(path), "sample", 100);
    }
    for path in ["src/held.rs", "src/new.rs"] {
        assert!(tool_support_xiu::indexes_path(&project, path), "{path}");
    }
    for path in ["gen/held.rs", "gen/new.rs", "file.txt", "new.txt"] {
        assert!(!tool_support_xiu::indexes_path(&project, path), "{path}");
    }
}
