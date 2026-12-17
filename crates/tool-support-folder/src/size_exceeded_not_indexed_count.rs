//! `size_exceeded_not_indexed_count`: how many files over the size limit the `not-indexed` reason counts.

use std::collections::HashMap;
use std::path::Path;

use ::shared_model::Language;
use ::graph_api::FileReads;
use ::graph_data::GraphError;

use crate::is_counted_source;

/// The files store keeps with no symbols because they are over the size limit (`FileReads::size_exceeded_paths`)
/// that are source files, which SPEC-ting-server rule 46's `not-indexed` reason counts: `is_counted_source` with the
/// project's custom extensions `overrides` and its `root`. The paths are whole, so a path-based source (a Play routes
/// file, a Shopify theme's JSON template) is classed fully; an over-size data file is not counted here.
pub fn size_exceeded_not_indexed_count(
    files: &dyn FileReads,
    overrides: Option<&HashMap<String, Language>>,
    root: &Path,
    sources: &dyn source_api::SourceLanguage,
) -> Result<usize, GraphError> {
    Ok(files.size_exceeded_paths()?.iter().filter(|path| is_counted_source(path, overrides, Some((sources, root)))).count())
}
