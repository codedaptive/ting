use std::path::{Path, PathBuf};

use ::vcs::TreeEntry;

use crate::{Revision, RevisionEntry, VcsError};

#[allow(clippy::type_complexity)]
pub struct RevisionVcs {
    pub files_at_revision: Box<dyn Fn(&Revision) -> Result<Vec<RevisionEntry>, VcsError>>,
    pub stored_contents_up_to: Box<dyn Fn(&[String], u64) -> Result<Vec<Vec<u8>>, VcsError>>,
    pub file_bytes_at_revision: Box<dyn Fn(&Revision, &str) -> Result<Option<Vec<u8>>, VcsError>>,
    pub tree_entry: Box<dyn Fn(&Revision, &Path) -> Result<Option<TreeEntry>, VcsError>>,
    pub ref_value: Box<dyn Fn(&str) -> Result<Option<Revision>, VcsError>>,
    pub ignore_rule_files: Box<dyn Fn(&Path) -> Result<Vec<PathBuf>, VcsError>>,
}
