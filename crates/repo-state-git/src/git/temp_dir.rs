//! Test support: `temp_dir`, the scratch folder each test that touches the disk works in.

/// A fresh empty temp folder for one test, canonical (macOS temp folders sit behind a symlink), removed when the
/// returned guard drops. Hold it in a local for the whole test: a temporary (`temp_dir(..).join(..)`) is removed at
/// the end of its statement.
pub fn temp_dir(name: &str) -> super::TestDir {
    let owner = ::shared::test_support::TempDir::new(&format!("sync-unit-{name}"));
    super::TestDir { path: owner.path.clone(), _owner: owner }
}
