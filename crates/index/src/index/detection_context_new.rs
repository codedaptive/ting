use std::cell::RefCell;
use std::collections::BTreeSet;
use std::path::Path;

use super::DetectionContext;
use ::shared::FileSource;

impl<'a> DetectionContext<'a> {
    pub fn new(root: &'a Path, files: &'a [String], source: &'a dyn FileSource) -> Self {
        Self { root, files, source, probed: RefCell::new(BTreeSet::new()) }
    }
}
