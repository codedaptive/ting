use project_fake::FakeProject;

#[test]
fn missing_and_repeated_paths_produce_no_records() {
    let project = FakeProject::new("/fixture");
    assert!(tool_support_state::used_records(&project, ["absent", "absent"]).is_empty());
}

#[test]
fn records_and_stale_paths_preserve_first_use_order() {
    use graph_data::StoreBatch;
    use graph_reader::contracts::rows::file;
    use shared_model::Language;
    use tool_support_state::{stale_files, used_records};

    let mut files = ["first.rs", "same.rs", "last.rs", "../outside", "/absolute"]
        .map(|path| file(path, Language::Rust));
    files[1].content_hash = source_model::hash_content("same");
    let rows = StoreBatch { files: &files, ..Default::default() };
    let mut project = FakeProject::with_rows("/fixture", &rows).unwrap();
    project.sources.insert("/fixture/same.rs", "same", 0);
    project.sources.insert("/fixture/first.rs", "changed", 0);
    let used = used_records(&project, ["last.rs", "same.rs", "last.rs", "../outside", "/absolute", "first.rs"]);
    assert_eq!(used.iter().map(|f| f.path.as_str()).collect::<Vec<_>>(),
        ["last.rs", "same.rs", "../outside", "/absolute", "first.rs"]);
    assert!(stale_files(&project, &[]).is_empty());
    assert_eq!(stale_files(&project, &used), ["last.rs", "first.rs"]);
}
