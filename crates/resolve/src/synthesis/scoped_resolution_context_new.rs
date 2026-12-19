use std::collections::BTreeSet;

use super::{LayerHeld, LayerReach, ScopedResolutionContext};
use ::resolve_base::context::ResolutionContext;

impl<'a> ScopedResolutionContext<'a> {
    pub(crate) fn new(inner: &'a dyn ResolutionContext, held: &LayerHeld, reach: &LayerReach) -> Self {
        let files: BTreeSet<_> = held.paths.iter()
            .chain(reach.nodes.iter().map(|node| &node.file_path))
            .filter(|path| inner.is_indexed_file(path))
            .chain(&reach.files)
            .collect();
        Self { inner, files: files.into_iter().cloned().collect() }
    }
}
