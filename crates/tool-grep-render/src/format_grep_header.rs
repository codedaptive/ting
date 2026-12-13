use tool_grep_index::result::GrepResult;
use std::collections::HashSet;

/// Port of grep-format.ts `formatGrepHeader`, counting distinct group paths.
pub fn format_grep_header(result: &GrepResult) -> String {
    format!(
        "\"{}\" — {} hits in {} symbols across {} files (searched {} indexed files)",
        result.pattern,
        result.total_hits,
        result.groups.len(),
        result
            .groups
            .iter()
            .map(|g| &g.path)
            .collect::<HashSet<_>>()
            .len(),
        result.files_searched
    )
}
