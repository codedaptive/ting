// codechi:test zut
use std::path::{Path, PathBuf};

use super::fake_vcs::FakeVcs;
use super::{Vcs, VcsError};

#[test]
fn lineage_records_the_requested_directory() {
    let vcs = FakeVcs::default();
    assert!(matches!(vcs.lineage(Path::new("/r")), Err(VcsError::Unavailable)));
    assert_eq!(*vcs.calls.borrow(), vec![("lineage", PathBuf::from("/r"))]);
}
