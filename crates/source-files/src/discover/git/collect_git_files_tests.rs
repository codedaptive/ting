// codechi:test zit
use super::GitFileScan;
use crate::discover::collect_git_files;
use crate::discover::UniquePaths;
use ccvcslib::{ChangedPath, OwnRepository, Revision, SiblingWorkingCopy, Vcs, VcsError, WorkingCopyFiles};
use std::path::{Path, PathBuf};

/// A `Vcs` whose scan root lists files and nested clones under `.git` and index folders, and owns those clones.
struct ListsGitParts {
    root: PathBuf,
}

impl Vcs for ListsGitParts {
    fn files(&self, dir: &Path) -> Result<WorkingCopyFiles, VcsError> {
        // Nested clones only at the root: `files` ignores `dir` otherwise, so a clone that is entered would list
        // itself again without end.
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
    fn ignored_folders(&self, _: &Path) -> Result<Vec<String>, VcsError> {
        Err(VcsError::Unavailable)
    }
    fn ignore_rule_files(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> {
        Err(VcsError::Unavailable)
    }
    fn nested_repositories(&self, _: &Path) -> Result<Vec<String>, VcsError> {
        Err(VcsError::Unavailable)
    }
    fn untracked_folders(&self, _: &Path) -> Result<Vec<String>, VcsError> {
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
    let fake = ListsGitParts { root: PathBuf::from("/collect-git-files-fake-root") };
    let (mut files, mut embedded) = (UniquePaths::default(), Vec::new());
    let mut scan = GitFileScan {
        vcs: &fake,
        files: &crate::DiskFileSource,
        include_ignored: None,
        folder: ".idx",
        paths: &mut files,
        embedded_roots: &mut embedded,
    };
    collect_git_files(&mut scan, &fake.root, "prefix/").unwrap();
    files.order.sort();
    assert_eq!(
        (files.order, embedded),
        (vec!["prefix/new.ts".to_string(), "prefix/tracked.ts".to_string()], Vec::<String>::new())
    );
}
