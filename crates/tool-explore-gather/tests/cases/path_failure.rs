#[cfg(unix)]
#[test]
fn symlink_loops_are_not_reported_as_missing_files() {
    use shared::Language;
    use tool_explore_gather::gather_explore;
    use tool_support_project::test_project::TestProject;

    // A nonempty index and an unresolved, extensionless path trigger the disk probe.
    let fixture = TestProject::new("path-error", &[("src/good.rs", Language::Rust, 1)], false);
    std::fs::create_dir(fixture.root().join("src")).unwrap();
    std::os::unix::fs::symlink("loop", fixture.root().join("src/loop")).unwrap();
    let Err(message) = gather_explore(&fixture.open(), "explain src/loop", 4, None) else {
        panic!("the failed probe was treated as a missing file");
    };
    assert!(message.contains("checking source `src/loop`"), "{message}");
}
