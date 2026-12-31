use std::cell::RefCell;
use std::collections::BTreeSet;
use std::path::Path;

use ::shared::FileSource;

pub struct DetectionContext<'a> {
    pub(super) root: &'a Path,
    pub(super) files: &'a [String],
    pub(super) source: &'a dyn FileSource,
    pub(super) probed: RefCell<BTreeSet<String>>,
}
