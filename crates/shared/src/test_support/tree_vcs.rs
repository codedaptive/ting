use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use ccvcslib::{ChangedPath, Revision, RevisionEntry, RevisionEntryKind as Kind, SiblingWorkingCopy, Vcs, VcsError, WorkingCopyFiles};

#[derive(Default)]
pub struct TreeVcs {
    pub entries: BTreeMap<&'static [u8], (Kind, &'static [u8])>,
    pub calls: Mutex<Vec<(&'static str, String)>>,
    pub short_reads: bool,
    pub fail_files: bool,
}

impl TreeVcs {
    pub fn new(rows: &[(&'static [u8], Kind, &'static [u8])]) -> Self {
        Self {
            entries: rows.iter().map(|&(path, kind, bytes)| (path, (kind, bytes))).collect(),
            calls: Mutex::default(),
            short_reads: false,
            fail_files: false,
        }
    }
}

impl Vcs for TreeVcs {
    fn revision(&self, root: &Path) -> Result<Revision, VcsError> {
        self.calls.lock().unwrap().push(("revision", root.to_str().unwrap().into()));
        Ok(Revision("a".repeat(40)))
    }

    fn files_at_revision(&self, _: &Path, _: &Revision) -> Result<Vec<RevisionEntry>, VcsError> {
        self.calls.lock().unwrap().push(("files_at_revision", String::new()));
        if self.fail_files {
            return Err(VcsError::Unavailable);
        }
        Ok(self.entries.iter().map(|(path, (kind, bytes))| {
            let name = String::from_utf8_lossy(path).into_owned();
            let size = matches!(kind, Kind::File | Kind::ExecutableFile | Kind::Link)
                .then(|| u64::try_from(bytes.len()).unwrap());
            RevisionEntry::new(*kind, name.clone(), name).with_path_bytes(path.to_vec()).with_size(size)
        }).collect())
    }

    fn stored_contents_up_to(&self, _: &Path, ids: &[String], max_bytes: u64) -> Result<Vec<Vec<u8>>, VcsError> {
        self.calls.lock().unwrap().push(("stored_contents_up_to", format!("{}@{max_bytes}", ids.join(","))));
        let mut contents: Vec<_> = ids.iter().map(|id| {
            let bytes = self.entries.iter().find(|(path, _)| String::from_utf8_lossy(path) == id.as_str())
                .map(|(_, (_, bytes))| *bytes).ok_or(VcsError::Unavailable)?;
            let len = usize::try_from(max_bytes).unwrap_or(usize::MAX).min(bytes.len());
            Ok(bytes[..len].to_vec())
        }).collect::<Result<_, VcsError>>()?;
        if self.short_reads {
            contents.pop();
        }
        Ok(contents)
    }

    fn changed_between(&self, _: &Path, _: &Revision, _: &Revision) -> Result<Vec<ChangedPath>, VcsError> { unimplemented!() }
    fn dirty_paths(&self, _: &Path) -> Result<Vec<String>, VcsError> { unimplemented!() }
    fn files(&self, _: &Path) -> Result<WorkingCopyFiles, VcsError> { unimplemented!() }
    fn is_ignored(&self, _: &Path, _: &Path) -> Result<bool, VcsError> { unimplemented!() }
    fn ignored_folders(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> { unimplemented!() }
    fn ignore_rule_files(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> { unimplemented!() }
    fn nested_repositories(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> { unimplemented!() }
    fn untracked_folders(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> { unimplemented!() }
    fn shared_store(&self, _: &Path) -> Result<PathBuf, VcsError> { unimplemented!() }
    fn sibling_working_copies(&self, _: &Path) -> Result<Vec<SiblingWorkingCopy>, VcsError> { unimplemented!() }
    fn working_copy_root(&self, _: &Path) -> Result<PathBuf, VcsError> { unimplemented!() }
    fn revision_distance(&self, _: &Path, _: &Revision, _: &Revision) -> Result<u64, VcsError> { unimplemented!() }
}
