// codechi:test rit
use std::fs;
use std::path::{Path, PathBuf};

use crate::discover::read_git_exclude_extra_patterns;
use ccvcslib::{ChangedPath, GitVcs, Revision, SiblingWorkingCopy, Vcs, VcsError, WorkingCopyFiles};

/// A `Vcs` that knows no repository but names one rule file for every folder.
struct NamesRuleFile(PathBuf);

impl Vcs for NamesRuleFile {
    fn ignore_rule_files(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> {
        Ok(vec![self.0.clone()])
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
    fn ignored_folders(&self, _: &Path) -> Result<Vec<String>, VcsError> {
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

mod integration {
    use super::*;

    #[test]
    #[ignore = "real temp dir"]
    fn read_git_exclude_extra_patterns_asks_the_vcs_it_is_given() {
        let base = std::env::temp_dir().join(format!("tessera-extra-excludes-fake-{}", std::process::id()));
        fs::create_dir_all(&base).unwrap();
        fs::write(base.join("rules"), "built/\n").unwrap();
        let lines = read_git_exclude_extra_patterns(&NamesRuleFile(base.join("rules")), &crate::DiskFileSource, &base.join("absent"));
        fs::remove_dir_all(&base).unwrap();
        assert_eq!(lines, ["built/"]);
    }

    #[test]
    #[ignore = "real temp dir"]
    fn reads_info_exclude_and_the_configured_excludes_file() {
        let root = std::env::temp_dir().join(format!("tessera-extra-excludes-{}", std::process::id()));
        fs::create_dir_all(root.join("repo")).unwrap();
        let repo = root.join("repo");
        shared::test_repo::git(&repo, &["init", "-q"]);
        fs::write(repo.join(".git/info/exclude"), "worktrees/\n").unwrap();
        fs::write(root.join("global-excludes"), "scratch/\n").unwrap();
        let excludes = root.join("global-excludes");
        shared::test_repo::git(&repo, &["config", "core.excludesFile", &excludes.to_string_lossy()]);
        let lines = read_git_exclude_extra_patterns(&GitVcs::default(), &crate::DiskFileSource, &repo);
        assert_eq!(lines.iter().filter(|line| *line == "worktrees/").count(), 1, "{lines:?}");
        assert!(lines.contains(&"scratch/".to_string()), "{lines:?}");
        fs::remove_dir_all(&root).unwrap();
    }

    /// A linked worktree reads its own `<common>/worktrees/<name>/info/exclude`, never the common
    /// `<common>/info/exclude`, as the fork does: it reads `info/exclude` under `resolveGitDir(root)`, the
    /// per-worktree git dir (4fdda779 src/extraction/index.ts:580-583).
    /// Joins `read_git_exclude_extra_patterns` with `ccvcslib::GitVcs` and real git's worktree layout.
    #[test]
    #[ignore = "real temp dir"]
    fn a_linked_worktree_reads_its_own_info_exclude_and_not_the_common_one() {
        let tmp = shared::test_repo::TempDir::new("extra-excludes-worktree");
        let repo = shared::test_repo::init_repo(&tmp.join("repo"));
        let worktree = tmp.join("wt");
        shared::test_repo::add_worktree(&repo, &worktree);
        let pointer = fs::read_to_string(worktree.join(".git")).unwrap();
        assert_eq!(pointer.trim(), format!("gitdir: {}", repo.join(".git/worktrees/wt").display()));
        fs::create_dir_all(repo.join(".git/worktrees/wt/info")).unwrap();
        fs::write(repo.join(".git/worktrees/wt/info/exclude"), "tessera-per-worktree-only/\n").unwrap();
        fs::write(repo.join(".git/info/exclude"), "tessera-common-only/\n").unwrap();
        let lines = read_git_exclude_extra_patterns(&GitVcs::default(), &crate::DiskFileSource, &worktree);
        assert!(lines.contains(&"tessera-per-worktree-only/".to_string()), "{lines:?}");
        assert!(!lines.contains(&"tessera-common-only/".to_string()), "{lines:?}");
    }
}
