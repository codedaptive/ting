use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use ccvcslib::{ChangedPath, Revision, RevisionEntryKind as Kind, SiblingWorkingCopy, TreeEntry, Vcs, VcsError, WorkingCopyFiles};

#[derive(Default)]
pub struct TreeVcs {
    pub entries: BTreeMap<&'static [u8], (Kind, &'static [u8])>,
    pub calls: Mutex<Vec<(&'static str, String)>>,
}

impl TreeVcs {
    pub fn new(rows: &[(&'static [u8], Kind, &'static [u8])]) -> Self {
        Self {
            entries: rows.iter().map(|&(path, kind, bytes)| (path, (kind, bytes))).collect(),
            calls: Mutex::default(),
        }
    }

    fn children(&self, path: &str) -> BTreeSet<&[u8]> {
        let prefix = if path.is_empty() { String::new() } else { format!("{path}/") };
        self.entries.keys().filter_map(|key| {
            let child = key.strip_prefix(prefix.as_bytes())?;
            child.split_inclusive(|&b| b == b'/').next()
        }).collect()
    }
}

impl Vcs for TreeVcs {
    fn revision(&self, root: &Path) -> Result<Revision, VcsError> {
        self.calls.lock().unwrap().push(("revision", root.to_str().unwrap().into()));
        Ok(Revision("a".repeat(40)))
    }

    fn tree_entry(&self, _: &Path, _: &Revision, path: &Path) -> Result<Option<TreeEntry>, VcsError> {
        let rel = path.to_str().unwrap();
        self.calls.lock().unwrap().push(("tree_entry", rel.into()));
        let kind = self.entries.get(rel.as_bytes()).map(|e| e.0)
            .or_else(|| (!self.children(rel).is_empty()).then_some(Kind::Folder));
        Ok(kind.map(|kind| TreeEntry { kind, id: Revision("b".repeat(40)) }))
    }

    fn stored_file_size(&self, _: &Path, _: &Revision, path: &Path) -> Result<Option<u64>, VcsError> {
        let rel = path.to_str().unwrap();
        self.calls.lock().unwrap().push(("stored_file_size", rel.into()));
        match self.entries.get(rel.as_bytes()) {
            Some((Kind::File | Kind::ExecutableFile | Kind::Link, bytes)) => Ok(Some(bytes.len() as u64)),
            Some((Kind::Folder | Kind::NestedRepository, _)) => Err(VcsError::Failed("not a file".into())),
            None if rel.is_empty() || !self.children(rel).is_empty() => Err(VcsError::Failed("not a file".into())),
            None => Ok(None),
        }
    }

    fn file_bytes_at_revision(&self, _: &Path, _: &Revision, path: &str) -> Result<Option<Vec<u8>>, VcsError> {
        self.calls.lock().unwrap().push(("file_bytes_at_revision", path.into()));
        if let Some((kind, bytes)) = self.entries.get(path.as_bytes()) {
            return Ok(matches!(kind, Kind::File | Kind::ExecutableFile | Kind::Link).then(|| bytes.to_vec()));
        }
        let children = self.children(path);
        if children.is_empty() && !path.is_empty() {
            return Ok(None);
        }
        let mut bytes = b"tree x\n\n".to_vec();
        for name in children {
            bytes.extend_from_slice(name);
            bytes.push(b'\n');
        }
        Ok(Some(bytes))
    }

    fn changed_between(&self, _: &Path, _: &Revision, _: &Revision) -> Result<Vec<ChangedPath>, VcsError> { unimplemented!() }
    fn dirty_paths(&self, _: &Path) -> Result<Vec<String>, VcsError> { unimplemented!() }
    fn files(&self, _: &Path) -> Result<WorkingCopyFiles, VcsError> { unimplemented!() }
    fn is_ignored(&self, _: &Path, _: &Path) -> Result<bool, VcsError> { unimplemented!() }
    fn ignored_folders(&self, _: &Path) -> Result<Vec<String>, VcsError> { unimplemented!() }
    fn ignore_rule_files(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> { unimplemented!() }
    fn nested_repositories(&self, _: &Path) -> Result<Vec<String>, VcsError> { unimplemented!() }
    fn untracked_folders(&self, _: &Path) -> Result<Vec<String>, VcsError> { unimplemented!() }
    fn shared_store(&self, _: &Path) -> Result<PathBuf, VcsError> { unimplemented!() }
    fn sibling_working_copies(&self, _: &Path) -> Result<Vec<SiblingWorkingCopy>, VcsError> { unimplemented!() }
    fn working_copy_root(&self, _: &Path) -> Result<PathBuf, VcsError> { unimplemented!() }
    fn revision_distance(&self, _: &Path, _: &Revision, _: &Revision) -> Result<u64, VcsError> { unimplemented!() }
}
