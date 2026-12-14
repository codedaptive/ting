use project_fake::FakeProject;

#[test]
fn missing_and_repeated_paths_produce_no_records() {
    let project = FakeProject::new("/fixture");
    assert!(tool_support_state::used_records(&project, ["absent", "absent"]).is_empty());
}

#[test]
fn stale_paths_follow_the_used_order() {
    use shared_model::Language;
    use tool_support_state::stale_files;
    let mut project = FakeProject::new("/fixture");
    project.put("same", "indexed");
    project.put("edited", "new");
    let rows = ["missing", "../escape", "same", "/absolute", "edited"]
        .map(|file| project_fake::record(file, Language::Rust, "indexed", 0));
    assert!(stale_files(&project, &[]).is_empty());
    assert_eq!(stale_files(&project, &rows), ["missing", "edited"]);
}
