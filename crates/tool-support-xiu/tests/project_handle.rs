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

#[test]
fn answers_read_the_project_and_reject_escaping_ids() {
    use project_fake::test_graph::{source_project, symbol};
    use tool_support_xiu::{answer_of, files_json, id_file};
    let node = symbol("id", shared_model::NodeKind::Function, "alpha", "lib.rs", 1);
    let mut project = source_project("answers", &[("lib.rs", "fn alpha() {}")], std::slice::from_ref(&node), &[]);
    let answer = answer_of(&project, &node, true).unwrap();
    assert!(!answer.stale);
    assert_eq!(answer.source.as_deref(), Some("fn alpha() {}"));
    let files = files_json(&project, &["lib.rs", "lib.rs"]);
    assert_eq!(files.as_array().unwrap().len(), 1);
    assert_eq!(files[0]["hash"], answer.hash);
    project.sources.insert(project.root.join("new.rs"), "new", 2);
    assert!(id_file(&project, "new.rs::alpha").is_some());
    assert!(id_file(&project, "./new.rs::alpha").is_none());
    project.sources.insert("/other.rs", "outside", 2);
    project.sources.symlink(project.root.join("link.rs"), "/other.rs");
    assert!(id_file(&project, "link.rs::alpha").is_none());
    assert!(files_json(&project, &["link.rs"])[0]["hash"].is_null());
    project.sources.insert(project.root.join("lib.rs"), "edited", 3);
    let stale = answer_of(&project, &node, true).unwrap();
    assert!(stale.stale && stale.source.is_none());
}
