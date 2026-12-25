// codechi:test zut
use std::path::{Path, PathBuf};

use super::commit_scope_digest::commit_scope_digest;
use crate::{ChangedPath, Revision, SiblingWorkingCopy, Vcs, VcsError, WorkingCopyFiles};

const CONFIG: &str = ::source_files::PROJECT_CONFIG_FILENAME;
const IGNORE: &str = ".gitignore";

type Files = &'static [(&'static str, &'static [u8])];

struct CommitFiles {
    first: Files,
    second: Files,
}

impl Vcs for CommitFiles {
    fn file_bytes_at_revision(&self, _: &Path, revision: &Revision, path: &str) -> Result<Option<Vec<u8>>, VcsError> {
        let files = if revision.0 == "c1" { self.first } else { self.second };
        Ok(files.iter().find(|(name, _)| *name == path).map(|(_, bytes)| bytes.to_vec()))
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

#[test]
fn commit_scope_digest_changes_exactly_when_a_scope_file_at_the_commit_changes() {
    let base: Files = &[(CONFIG, b"{}"), (IGNORE, b"gen.rs\n")];
    #[rustfmt::skip]
    let rows: [(&str, Files, Files, &str, bool); 7] = [
        ("the same scope files at both commits", base, base, "/repo", true),
        ("the same scope files read through another folder: folders are not hashed", base, base, "/elsewhere", true),
        ("the project config file differs at the second commit", base, &[(CONFIG, br#"{"exclude":["gen.rs"]}"#), (IGNORE, b"gen.rs\n")], "/repo", false),
        (".gitignore differs at the second commit", base, &[(CONFIG, b"{}"), (IGNORE, b"other.rs\n")], "/repo", false),
        ("an empty .gitignore at the second commit where the first has none", &[(CONFIG, b"{}")], &[(CONFIG, b"{}"), (IGNORE, b"")], "/repo", false),
        ("the same text in the project config file at one and .gitignore at the other", &[(CONFIG, b"x")], &[(IGNORE, b"x")], "/repo", false),
        ("non-UTF-8 bytes that decode lossily to the same text: raw bytes are hashed", &[(IGNORE, b"\xff")], &[(IGNORE, b"\xfe")], "/repo", false),
    ];
    for (row, first, second, other_dir, equal) in rows {
        let vcs = CommitFiles { first, second };
        let before = commit_scope_digest(&vcs, Path::new("/repo"), &Revision("c1".into()));
        let after = commit_scope_digest(&vcs, Path::new(other_dir), &Revision("c2".into()));
        assert_eq!(before == after, equal, "{row}");
    }
}
