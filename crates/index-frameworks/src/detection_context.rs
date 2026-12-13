//! Filesystem inputs for project framework detection.

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::path::Path;

/// The fork's detection context (`4fdda779`, `src/extraction/index.ts`:2214-2293).
/// Graph queries are empty because detection uses filesystem inputs, including during sync when the store is populated.
/// The context records the paths its filesystem probes are given (`probed`), so a caller can tell what an answer read.
pub struct DetectionContext<'a> {
    pub(super) root: &'a Path,
    pub(super) files: &'a [String],
    /// Every path a filesystem probe was given (`read_file`, `file_exists`, `is_directory`, `list_directories`), as
    /// given: root-relative. `probed` lists them.
    pub(super) probed: RefCell<BTreeSet<String>>,
}
