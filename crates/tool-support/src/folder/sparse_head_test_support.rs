use std::sync::atomic::{AtomicUsize, Ordering};
use std::path::{Path, PathBuf};

use ::ccvcslib::{
    ChangedPath, Changes, ChangesSince, ConfigScope, ConfigSetting, Revision, RevisionEntry,
    RevisionEntryKind, SiblingWorkingCopy, TrackedEntry, Vcs, VcsError, WorkingCopyFiles,
};

#[derive(Default)]
pub(crate) struct SparseHead {
    pub root: PathBuf,
    pub error: Option<VcsError>,
    pub blob: Option<(&'static str, &'static [u8])>,
    pub changed: Option<Vec<ChangedPath>>,
    pub tracked: Option<Vec<TrackedEntry>>,
    pub tracked_error: Option<VcsError>,
    pub revision_error: bool,
    pub sparse_error: Option<VcsError>,
    pub checkout_off: bool,
    pub checkout_covering: bool,
    pub config_value: Option<&'static str>,
    pub config_missing: bool,
    pub config_error: Option<VcsError>,
    pub root_calls: AtomicUsize,
    pub sparse_calls: AtomicUsize,
}

impl Vcs for SparseHead {
    fn working_copy_root(&self, _: &Path) -> Result<PathBuf, VcsError> {
        self.root_calls.fetch_add(1, Ordering::Relaxed);
        match &self.error {
            Some(VcsError::NotAWorkingCopy) => Err(VcsError::NotAWorkingCopy),
            Some(VcsError::Unavailable) => Err(VcsError::Unavailable),
            Some(VcsError::Failed(message)) => Err(VcsError::Failed(message.clone())),
            Some(_) => unreachable!(),
            None => Ok(self.root.clone()),
        }
    }

    fn is_sparse(&self, _: &Path) -> Result<bool, VcsError> {
        self.sparse_calls.fetch_add(1, Ordering::Relaxed);
        match &self.sparse_error {
            Some(VcsError::NotAWorkingCopy) => Err(VcsError::NotAWorkingCopy),
            Some(VcsError::Unavailable) => Err(VcsError::Unavailable),
            Some(VcsError::Failed(message)) => Err(VcsError::Failed(message.clone())),
            Some(_) => unreachable!(),
            None => Ok(!self.checkout_off && !self.checkout_covering),
        }
    }

    fn config_origin(&self, dir: &Path, key: &str) -> Result<Option<ConfigSetting>, VcsError> {
        assert_eq!(key, "core.sparseCheckout");
        if let Some(error) = &self.config_error {
            return Err(error.clone());
        }
        if self.config_missing {
            return Ok(None);
        }
        let value = self.config_value.unwrap_or(if self.checkout_covering { "true" } else { "false" });
        Ok(Some(ConfigSetting {
            value: value.into(),
            scope: ConfigScope::Local,
            origin: dir.join(".git/config"),
        }))
    }

    fn sparse_leaves_out(&self, _: &Path, path: &str) -> Result<bool, VcsError> {
        if path.split('/').any(|part| part == "faulty") {
            return Err(VcsError::Unavailable);
        }
        Ok(path.split('/').any(|part| part == "left"))
    }

    fn revision(&self, _: &Path) -> Result<Revision, VcsError> {
        if self.revision_error {
            return Err(VcsError::Unavailable);
        }
        Ok(Revision("tip".into()))
    }

    fn files_at_revision(&self, _: &Path, revision: &Revision) -> Result<Vec<RevisionEntry>, VcsError> {
        assert_eq!(revision.0, "tip");
        let (path, bytes) = self.blob.unwrap();
        Ok(vec![RevisionEntry::new(RevisionEntryKind::File, "head-blob", path)
            .with_size(Some(bytes.len().try_into().unwrap()))])
    }

    fn stored_contents_up_to(&self, _: &Path, ids: &[String], _: u64) -> Result<Vec<Vec<u8>>, VcsError> {
        assert_eq!(ids, ["head-blob"]);
        let (_, bytes) = self.blob.unwrap();
        Ok(vec![bytes.to_vec()])
    }

    fn changes(&self, _: &Path, _: &ChangesSince) -> Result<Option<Changes>, VcsError> {
        Ok(self.changed.clone().map(|paths| Changes { paths, patch: None }))
    }

    fn changed_between(&self, _: &Path, _: &Revision, _: &Revision) -> Result<Vec<ChangedPath>, VcsError> { unimplemented!() }
    fn dirty_paths(&self, _: &Path) -> Result<Vec<String>, VcsError> { Ok(Vec::new()) }
    fn tracked_entries(&self, _: &Path) -> Result<Vec<TrackedEntry>, VcsError> {
        match &self.tracked_error {
            Some(error) => Err(error.clone()),
            None => Ok(self.tracked.clone().unwrap_or_default()),
        }
    }
    fn files(&self, _: &Path) -> Result<WorkingCopyFiles, VcsError> { unimplemented!() }
    fn is_ignored(&self, _: &Path, _: &Path) -> Result<bool, VcsError> { unimplemented!() }
    fn ignored_folders(&self, _: &Path) -> Result<Vec<std::path::PathBuf>, VcsError> { unimplemented!() }
    fn ignore_rule_files(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> { Ok(Vec::new()) }
    fn nested_repositories(&self, _: &Path) -> Result<Vec<std::path::PathBuf>, VcsError> { unimplemented!() }
    fn untracked_folders(&self, _: &Path) -> Result<Vec<std::path::PathBuf>, VcsError> { unimplemented!() }
    fn shared_store(&self, _: &Path) -> Result<PathBuf, VcsError> { unimplemented!() }
    fn sibling_working_copies(&self, _: &Path) -> Result<Vec<SiblingWorkingCopy>, VcsError> { unimplemented!() }
    fn revision_distance(&self, _: &Path, _: &Revision, _: &Revision) -> Result<u64, VcsError> { unimplemented!() }
}
