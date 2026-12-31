// codechi:test zut
use std::path::{Path, PathBuf};

use super::fake_vcs::FakeVcs;
use super::{Vcs, VcsError};

#[test]
fn config_origin_forwards_arguments_and_records_the_directory() {
    for (row, custom) in [("default", false), ("custom", true)] {
        let vcs = if custom {
            FakeVcs {
                config_origin: Box::new(|dir, key| {
                    assert_eq!(dir, Path::new("/r"));
                    assert_eq!(key, "core.sparseCheckout");
                    Err(VcsError::Failed("config failed".into()))
                }),
                ..FakeVcs::default()
            }
        } else {
            FakeVcs::default()
        };
        let result = vcs.config_origin(Path::new("/r"), "core.sparseCheckout");
        if custom {
            assert_eq!(result, Err(VcsError::Failed("config failed".into())), "{row}");
        } else {
            assert_eq!(result, Ok(None), "{row}");
        }
        assert_eq!(*vcs.calls.borrow(), vec![("config_origin", PathBuf::from("/r"))], "{row}");
    }
}

#[test]
fn lineage_records_the_requested_directory() {
    let vcs = FakeVcs::default();
    assert!(matches!(vcs.lineage(Path::new("/r")), Err(VcsError::Unavailable)));
    assert_eq!(*vcs.calls.borrow(), vec![("lineage", PathBuf::from("/r"))]);
}
