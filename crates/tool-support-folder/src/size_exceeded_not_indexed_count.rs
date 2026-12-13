//! `size_exceeded_not_indexed_count`: how many files over the size limit the `not-indexed` reason counts.

use std::collections::HashMap;
use std::path::Path;

use ::shared::Language;
use ::store::{FileReads, StoreError};

use crate::is_counted_source;

/// The files store keeps with no symbols because they are over the size limit (`FileReads::size_exceeded_paths`)
/// that are source files, which SPEC-ting-server rule 46's `not-indexed` reason counts: `is_counted_source` with the
/// project's custom extensions `overrides` and its `root`. The paths are whole, so a path-based source (a Play routes
/// file, a Shopify theme's JSON template) is classed fully; an over-size data file is not counted here.
pub fn size_exceeded_not_indexed_count(
    files: &dyn FileReads,
    overrides: Option<&HashMap<String, Language>>,
    root: &Path,
) -> Result<usize, StoreError> {
    Ok(files.size_exceeded_paths()?.iter().filter(|path| is_counted_source(path, overrides, Some(root))).count())
}
