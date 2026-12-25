// codechi:test zut
use std::path::{Path, PathBuf};

use super::branch_tips_now::branch_tips_now;
use ::repo_state::{ChangedPath, Revision, SiblingWorkingCopy, Vcs, VcsError, WorkingCopyFiles};
use ::store::registry::BranchTip;

struct Refs;

impl Vcs for Refs {
    fn ref_value(&self, _: &Path, name: &str) -> Result<Option<Revision>, VcsError> {
        match name {
            "refs/heads/main" => Ok(Some(Revision("m1".into()))),
            "refs/heads/zone" => Ok(Some(Revision("z2".into()))),
            "refs/heads/broken" => Err(VcsError::Unavailable),
            _ => Ok(None),
        }
    }
    fn revision(&self, _: &Path) -> Result<Revision, VcsError> { Err(VcsError::Unavailable) }
    fn changed_between(&self, _: &Path, _: &Revision, _: &Revision) -> Result<Vec<ChangedPath>, VcsError> { Err(VcsError::Unavailable) }
    fn dirty_paths(&self, _: &Path) -> Result<Vec<String>, VcsError> { Err(VcsError::Unavailable) }
    fn files(&self, _: &Path) -> Result<WorkingCopyFiles, VcsError> { Err(VcsError::Unavailable) }
    fn is_ignored(&self, _: &Path, _: &Path) -> Result<bool, VcsError> { Err(VcsError::Unavailable) }
    fn ignored_folders(&self, _: &Path) -> Result<Vec<String>, VcsError> { Err(VcsError::Unavailable) }
    fn ignore_rule_files(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> { Err(VcsError::Unavailable) }
    fn nested_repositories(&self, _: &Path) -> Result<Vec<String>, VcsError> { Err(VcsError::Unavailable) }
    fn untracked_folders(&self, _: &Path) -> Result<Vec<String>, VcsError> { Err(VcsError::Unavailable) }
    fn shared_store(&self, _: &Path) -> Result<PathBuf, VcsError> { Err(VcsError::Unavailable) }
    fn sibling_working_copies(&self, _: &Path) -> Result<Vec<SiblingWorkingCopy>, VcsError> { Err(VcsError::Unavailable) }
    fn working_copy_root(&self, _: &Path) -> Result<PathBuf, VcsError> { Err(VcsError::Unavailable) }
    fn revision_distance(&self, _: &Path, _: &Revision, _: &Revision) -> Result<u64, VcsError> { Err(VcsError::Unavailable) }
}

fn tip(branch: &str, commit: &str) -> BranchTip {
    BranchTip { branch: branch.into(), commit: commit.into() }
}

#[test]
fn branch_tips_now_reads_each_branch_ref_and_leaves_out_the_unreadable() {
    #[rustfmt::skip]
    let rows: [(&str, &[&str], Vec<BranchTip>); 5] = [
        ("no branches", &[], vec![]),
        ("one branch", &["zone"], vec![tip("zone", "z2")]),
        ("two branches, in the order asked", &["zone", "main"], vec![tip("zone", "z2"), tip("main", "m1")]),
        ("a branch with no ref is left out", &["gone", "main"], vec![tip("main", "m1")]),
        ("a branch whose ref cannot be read is left out", &["broken", "zone"], vec![tip("zone", "z2")]),
    ];
    for (row, branches, expected) in rows {
        let branches: Vec<String> = branches.iter().map(|branch| branch.to_string()).collect();
        assert_eq!(branch_tips_now(&Refs, Path::new("/repo"), &branches), expected, "{row}");
    }
}
