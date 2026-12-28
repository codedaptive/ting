pub fn temp_dir(name: &str) -> super::TestDir {
    let owner = ::shared::test_support::TempDir::new(&format!("sync-unit-{name}"));
    super::TestDir { path: owner.path.clone(), _owner: owner }
}
