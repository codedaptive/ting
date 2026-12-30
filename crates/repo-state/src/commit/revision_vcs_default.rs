use super::revision_vcs::RevisionVcs;
use crate::VcsError;

impl Default for RevisionVcs {
    fn default() -> Self {
        RevisionVcs {
            files_at_revision: Box::new(|_| Err(VcsError::Unavailable)),
            stored_contents_up_to: Box::new(|_, _| Err(VcsError::Unavailable)),
            file_bytes_at_revision: Box::new(|_, _| Err(VcsError::Unavailable)),
            tree_entry: Box::new(|_, _| Err(VcsError::Unavailable)),
            ref_value: Box::new(|_| Err(VcsError::Unavailable)),
            ignore_rule_files: Box::new(|_| Err(VcsError::Unavailable)),
        }
    }
}
