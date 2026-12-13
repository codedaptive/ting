//! Construct the filesystem context from the run's discovered file list.

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::path::Path;

use crate::detection_context::DetectionContext;

impl<'a> DetectionContext<'a> {
    /// Start detection with the files discovered under this root.
    pub fn new(root: &'a Path, files: &'a [String]) -> Self {
        Self { root, files, probed: RefCell::new(BTreeSet::new()) }
    }
}
