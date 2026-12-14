//! `not_indexed_pairs`: the three not-indexed counts of a whole-tree walk, as metadata pairs.

use graph_data::status::{NOT_INDEXED_IGNORED_DATA_KEY, NOT_INDEXED_PASSED_OVER_DATA_KEY, NOT_INDEXED_PASSED_OVER_KEY};
use ::source_data::ScanSkipStats;

/// The pairs a whole-tree walk's closing write records from `stats` (server spec rule 46), in this order: the code
/// files passed over for their extension under `NOT_INDEXED_PASSED_OVER_KEY`, the data files passed over under
/// `NOT_INDEXED_PASSED_OVER_DATA_KEY`, then every ignored path, all of which are data, under
/// `NOT_INDEXED_IGNORED_DATA_KEY`; each a decimal string, "0" when none.
pub fn not_indexed_pairs(stats: &ScanSkipStats) -> [(&'static str, String); 3] {
    [
        (NOT_INDEXED_PASSED_OVER_KEY, stats.passed_over_code.to_string()),
        (NOT_INDEXED_PASSED_OVER_DATA_KEY, stats.passed_over_data.to_string()),
        (NOT_INDEXED_IGNORED_DATA_KEY, stats.ignored_paths.to_string()),
    ]
}
