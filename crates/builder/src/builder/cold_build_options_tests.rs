// codechi:test zut
use std::path::Path;

use super::cold_build_options;
use ::index::COLD_BUILD_FILES_PER_BATCH;
use ::repo_state::git::fake_vcs::FakeVcs;

#[test]
fn plain_build_uses_the_supplied_git_and_cold_batch_without_a_scan_override() {
    let git = FakeVcs::default();
    let options = cold_build_options(Path::new("/repo"), None, &git);
    assert_eq!(options.files_per_batch, COLD_BUILD_FILES_PER_BATCH);
    assert!(options.scan.is_none());
    assert!(std::ptr::addr_eq(options.git.unwrap(), &git));
}
