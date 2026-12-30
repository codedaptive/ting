// codechi:test zit
use std::fs;
use std::path::{Path, PathBuf};

use crate::discover::discover_embedded_repo_roots_with;
use crate::discover::ScanConfig;
use ccvcslib::{ChangedPath, OwnRepository, Revision, SiblingWorkingCopy, Vcs, VcsError, WorkingCopyFiles};

mod integration {
    use super::*;

    struct ListsUntrackedSub {
        store: bool,
        listing: Option<(PathBuf, WorkingCopyFiles)>,
    }

    impl Vcs for ListsUntrackedSub {
        fn shared_store(&self, dir: &Path) -> Result<PathBuf, VcsError> {
            if self.store { Ok(dir.join(".git")) } else { Err(VcsError::Unavailable) }
        }
        fn untracked_folders(&self, dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
            if let Some((root, entries)) = &self.listing {
                return Ok(if dir == root { entries.untracked.clone() } else { vec![] });
            }
            Ok(vec!["sub/".into()])
        }
        fn own_repository(&self, dir: &Path) -> Result<OwnRepository, VcsError> {
            if self.listing.is_some() || dir.join(".git").exists() {
                return Ok(OwnRepository::Embedded);
            }
            Ok(OwnRepository::None)
        }
        fn revision(&self, _: &Path) -> Result<Revision, VcsError> {
            Err(VcsError::Unavailable)
        }
        fn changed_between(&self, _: &Path, _: &Revision, _: &Revision) -> Result<Vec<ChangedPath>, VcsError> {
            Err(VcsError::Unavailable)
        }
        fn dirty_paths(&self, _: &Path) -> Result<Vec<String>, VcsError> {
            Err(VcsError::Unavailable)
        }
        fn files(&self, _: &Path) -> Result<WorkingCopyFiles, VcsError> {
            Err(VcsError::Unavailable)
        }
        fn is_ignored(&self, _: &Path, _: &Path) -> Result<bool, VcsError> {
            Err(VcsError::Unavailable)
        }
        fn ignored_folders(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> {
            Ok(vec![])
        }
        fn ignore_rule_files(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> {
            Ok(vec![])
        }
        fn nested_repositories(&self, dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
            if let Some((root, entries)) = &self.listing {
                return Ok(if dir == root { entries.nested.clone() } else { vec![] });
            }
            Err(VcsError::Unavailable)
        }
        fn sibling_working_copies(&self, _: &Path) -> Result<Vec<SiblingWorkingCopy>, VcsError> {
            Err(VcsError::Unavailable)
        }
        fn working_copy_root(&self, _: &Path) -> Result<PathBuf, VcsError> {
            Err(VcsError::Unavailable)
        }
        fn revision_distance(&self, _: &Path, _: &Revision, _: &Revision) -> Result<u64, VcsError> {
            Err(VcsError::Unavailable)
        }
    }

    #[test]
    fn discover_embedded_repo_roots_with_asks_the_vcs_it_is_given() {
        let root = std::env::temp_dir().join(format!("tessera-embedded-with-{}", std::process::id()));
        fs::create_dir_all(root.join("sub/.git")).unwrap();
        let rows: [(bool, &[&str]); 2] = [(true, &["sub/"]), (false, &[])];
        for (store, expected) in rows {
            let vcs = ListsUntrackedSub { store, listing: None };
            let roots = discover_embedded_repo_roots_with(&vcs, &crate::DiskFileSource, &root, &ScanConfig::default());
            assert_eq!(roots, expected, "store {store}");
        }
        fs::remove_dir_all(&root).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn only_slash_marked_untracked_entries_are_candidates() {
        use std::ffi::OsStr;
        use std::os::unix::ffi::OsStrExt;
        use ::shared::test_support::{FileSourceFixture, MemoryFileSource};

        let root = Path::new("/repo");
        let files = MemoryFileSource::from_fixture(root, &FileSourceFixture::contract(), None, true);
        let entries = vec![
            "same/".into(),
            "same".into(),
            OsStr::from_bytes(b"n\xff/").into(),
            OsStr::from_bytes(b"n\xff").into(),
        ];
        let listing = WorkingCopyFiles { untracked: entries, ..WorkingCopyFiles::default() };
        let vcs = ListsUntrackedSub { store: true, listing: Some((root.to_path_buf(), listing)) };
        assert_eq!(
            discover_embedded_repo_roots_with(&vcs, &files, root, &ScanConfig::default()),
            ["same/", "n\u{FFFD}/"]
        );
    }

    #[cfg(unix)]
    #[test]
    fn nested_entries_keep_exactly_one_trailing_slash_in_listing_order() {
        use std::ffi::OsStr;
        use std::os::unix::ffi::OsStrExt;
        use ::shared::test_support::{FileSourceFixture, MemoryFileSource};

        let root = Path::new("/repo");
        let files = MemoryFileSource::from_fixture(root, &FileSourceFixture::contract(), None, true);
        let listing = WorkingCopyFiles {
            nested: vec![
                OsStr::from_bytes(b"n\xff").into(),
                OsStr::from_bytes(b"n\xff/").into(),
                "same".into(),
                "same/".into(),
            ],
            ..WorkingCopyFiles::default()
        };
        let vcs = ListsUntrackedSub { store: true, listing: Some((root.to_path_buf(), listing)) };
        assert_eq!(
            discover_embedded_repo_roots_with(&vcs, &files, root, &ScanConfig::default()),
            ["n\u{FFFD}/", "n\u{FFFD}/", "same/", "same/"]
        );
    }
}
