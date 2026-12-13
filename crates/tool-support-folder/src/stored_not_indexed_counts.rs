//! `stored_not_indexed_counts`: the files and paths not in the index, by class, from what the index holds.

use std::collections::HashMap;

use ::shared::Language;
use ::store::{FileReads, StoreError, SyncReads};

use crate::{is_counted_source, NotIndexedCounts};

/// The metadata keys holding the last whole-tree walk's counts: source files discovery passed over for their
/// extension (counted as code), and the data files it passed over and ignored paths (counted as data). Sync writes
/// them; the strings are written out here because tools takes no dependency on the `index` crate.
const PASSED_OVER_KEY: &str = "not_indexed_passed_over";
const PASSED_OVER_DATA_KEY: &str = "not_indexed_passed_over_data";
const IGNORED_DATA_KEY: &str = "not_indexed_ignored_data";

/// SPEC-ting-server rule 46's files not in the index, from what the index holds. `code`: store's failed-parse
/// and needs-reindex files (`FileReads::failed_parse_count`, all source, since Ting parses them), the no-extractor
/// and fallback-read files whose extension is a source file's (`is_counted_source` with the project's custom
/// extensions `overrides`; the per-extension keys carry no path, so a path-based source such as a Shopify JSON
/// template cannot be told apart here), and the walk's passed-over source files. `data`: the no-extractor and
/// fallback-read files of any other extension, and the walk's passed-over data files and ignored paths. Store's
/// per-extension maps leave out a file with no extension, so it is not counted. `metadata` answers from the topmost
/// layer that holds a key, else the base (`SyncReads` on an overlay); a key absent everywhere, or whose value is not
/// a whole number, adds 0.
pub fn stored_not_indexed_counts(
    files: &dyn FileReads,
    metadata: &dyn SyncReads,
    overrides: Option<&HashMap<String, Language>>,
) -> Result<NotIndexedCounts, StoreError> {
    let mut counts = NotIndexedCounts {
        code: files.failed_parse_count()? + walk_count(metadata, PASSED_OVER_KEY)?,
        data: walk_count(metadata, PASSED_OVER_DATA_KEY)? + walk_count(metadata, IGNORED_DATA_KEY)?,
    };
    let no_extractor = files.no_extractor_counts_by_extension()?;
    for (extension, count) in no_extractor.into_iter().chain(files.fallback_only_counts_by_extension()?) {
        if is_counted_source(&format!("x.{extension}"), overrides, None) {
            counts.code += count;
        } else {
            counts.data += count;
        }
    }
    Ok(counts)
}

/// The whole number stored under `key`, or 0 when it is absent or does not parse.
fn walk_count(metadata: &dyn SyncReads, key: &str) -> Result<usize, StoreError> {
    Ok(metadata.metadata(key)?.and_then(|value| value.parse::<usize>().ok()).unwrap_or(0))
}
