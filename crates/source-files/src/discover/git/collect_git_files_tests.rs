// codechi:test zit
use super::GitFileScan;
use crate::discover::collect_git_files;
use crate::discover::UniquePaths;
use ccvcslib::{ChangedPath, OwnRepository, Revision, SiblingWorkingCopy, Vcs, VcsError, WorkingCopyFiles};
use std::path::{Path, PathBuf};

struct ListsGitParts {
    root: PathBuf,
    listing: Option<WorkingCopyFiles>,
}

impl Vcs for ListsGitParts {
    fn files(&self, dir: &Path) -> Result<WorkingCopyFiles, VcsError> {
        if let Some(listing) = &self.listing {
            assert_eq!(dir, self.root);
            return Ok(listing.clone());
        }
        let nested = if dir == self.root {
            vec![".idx/clone".into(), ".ccting-wsl/clone".into(), ".codegraph-wsl/clone".into()]
        } else {
            Vec::new()
        };
        Ok(WorkingCopyFiles {
            tracked: vec![
                "a/.git/tracked.ts".into(),
                ".ccting/tracked.ts".into(),
                ".ccting-wsl/tracked.ts".into(),
                ".codegraph/tracked.ts".into(),
                ".codegraph-wsl/tracked.ts".into(),
                ".idx/tracked.ts".into(),
                "tracked.ts".into(),
            ],
            untracked: vec![
                "a/.git/new.ts".into(),
                ".ccting/new.ts".into(),
                ".ccting-wsl/new.ts".into(),
                ".codegraph/new.ts".into(),
                ".codegraph-wsl/new.ts".into(),
                ".idx/new.ts".into(),
                ".idx/clone/".into(),
                "new.ts".into(),
            ],
            nested,
        })
    }
    fn own_repository(&self, dir: &Path) -> Result<OwnRepository, VcsError> {
        #[cfg(unix)]
        {
            use std::os::unix::ffi::OsStrExt;
            if dir == self.root.join(std::ffi::OsStr::from_bytes(b"\xff.ts")) {
                return Ok(OwnRepository::Embedded);
            }
        }
        let clones = [".idx/clone", ".ccting-wsl/clone", ".codegraph-wsl/clone"];
        if clones.iter().any(|clone| dir == self.root.join(clone)) {
            Ok(OwnRepository::Embedded)
        } else {
            Ok(OwnRepository::None)
        }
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
    fn is_ignored(&self, _: &Path, _: &Path) -> Result<bool, VcsError> {
        Err(VcsError::Unavailable)
    }
    fn ignored_folders(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> {
        Err(VcsError::Unavailable)
    }
    fn ignore_rule_files(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> {
        Err(VcsError::Unavailable)
    }
    fn nested_repositories(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> {
        Err(VcsError::Unavailable)
    }
    fn untracked_folders(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> {
        Err(VcsError::Unavailable)
    }
    fn shared_store(&self, _: &Path) -> Result<PathBuf, VcsError> {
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
fn collect_git_files_skips_git_and_index_parts_in_files_and_embedded_roots() {
    let fake = ListsGitParts { root: PathBuf::from("/collect-git-files-fake-root"), listing: None };
    let (mut files, mut embedded) = (UniquePaths::default(), Vec::new());
    let mut scan = GitFileScan {
        vcs: &fake,
        files: &crate::DiskFileSource,
        include_ignored: None,
        folder: ".idx",
        paths: &mut files,
        unnamed: &mut Vec::new(),
        embedded_roots: &mut embedded,
    };
    collect_git_files(&mut scan, &fake.root, "prefix/").unwrap();
    files.order.sort();
    assert_eq!(
        (files.order, embedded),
        (vec!["prefix/new.ts".to_string(), "prefix/tracked.ts".to_string()], Vec::<String>::new())
    );
}

#[cfg(unix)]
#[test]
fn collect_git_files_separates_raw_entries_without_descending() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;
    use ::shared::test_support::{FileSourceFixture, MemoryFileSource};
    use ::shared::EntryKind::{Directory, File};

    let root = Path::new("/repo");
    let files = MemoryFileSource::from_fixture(root, &FileSourceFixture::contract(), None, true);
    let raw = |bytes: &[u8]| PathBuf::from(OsStr::from_bytes(bytes));
    for (case, tracked, untracked, nested, expected) in [
        ("files", vec![raw(b"\xfe.ts")], vec![raw(b"\xff.ts")], vec![], vec![File, File]),
        ("embedded", vec![], vec![raw(b"\xff.ts/")], vec![], vec![Directory]),
        ("not embedded", vec![], vec![raw(b"\xfe.ts/")], vec![], vec![]),
        ("gitlink", vec![], vec![], vec![raw(b"\xff.ts")], vec![Directory]),
        ("one folder", vec![raw(b"\xff/a.rs")], vec![raw(b"\xff/b.rs")], vec![], vec![Directory]),
    ] {
        let mut listing = WorkingCopyFiles { tracked, untracked, nested };
        listing.tracked.push("tracked.ts".into());
        let fake = ListsGitParts { root: root.to_path_buf(), listing: Some(listing) };
        let mut scan = GitFileScan {
            vcs: &fake,
            files: &files,
            include_ignored: None,
            folder: ".idx",
            paths: &mut UniquePaths::default(),
            unnamed: &mut Vec::new(),
            embedded_roots: &mut Vec::new(),
        };
        collect_git_files(&mut scan, root, "prefix/").unwrap();
        assert_eq!(scan.paths.order, ["prefix/tracked.ts"], "{case}");
        assert!(scan.embedded_roots.is_empty(), "{case}");
        assert!(scan.unnamed.iter().all(|record| record.parent == "prefix/"), "{case}");
        assert_eq!(scan.unnamed.iter().map(|record| record.entry.kind).collect::<Vec<_>>(), expected, "{case}");
    }
}
