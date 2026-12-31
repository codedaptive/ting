use std::cell::RefCell;

use super::fake_vcs::FakeVcs;
use super::VcsError;

impl Default for FakeVcs {
    fn default() -> Self {
        FakeVcs {
            revision: Box::new(|_| Err(VcsError::Unavailable)),
            changed_between: Box::new(|_, _, _| Err(VcsError::Unavailable)),
            file_at_revision: Box::new(|_, _, _| Err(VcsError::Unavailable)),
            files_at_revision: Box::new(|_, _| Err(VcsError::Unavailable)),
            dirty_paths: Box::new(|_| Err(VcsError::Unavailable)),
            files: Box::new(|_| Err(VcsError::Unavailable)),
            tracked_entries: Box::new(|_| Err(VcsError::Unavailable)),
            ignore_rule_files: Box::new(|_| Err(VcsError::Unavailable)),
            ignore_rule_files_by_role: Box::new(|_| Err(VcsError::Unavailable)),
            shared_store: Box::new(|_| Err(VcsError::Unavailable)),
            sibling_working_copies: Box::new(|_| Err(VcsError::Unavailable)),
            working_copy_root: Box::new(|_| Err(VcsError::Unavailable)),
            is_sparse: Box::new(|_| Err(VcsError::Unavailable)),
            sparse_leaves_out: Box::new(|_, _| Err(VcsError::Unavailable)),
            revision_distance: Box::new(|_, _, _| Err(VcsError::Unavailable)),
            lineage: Box::new(|_| Err(VcsError::Unavailable)),
            config_origin: Box::new(|_, _| Ok(None)),
            calls: RefCell::new(Vec::new()),
        }
    }
}
