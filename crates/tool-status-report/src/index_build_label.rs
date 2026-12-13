//! `index_build_label`: the version text of the status `Index built with` line.

/// The fork's `formatIndexBuildVersion` (`4fdda779`, `src/mcp/index-version-warning.ts`:30-34): the extraction
/// version, or `unknown` when the index carries none; an index with no version stamp (or an empty one) was built by
/// an earlier Ting version; otherwise the version with one leading `v` removed, then prefixed with `v`.
pub(super) fn index_build_label(version: Option<&str>, extraction_version: Option<i64>) -> String {
    let extraction = extraction_version.map_or("unknown".to_string(), |n| n.to_string());
    match version.filter(|v| !v.is_empty()) {
        None => format!("an earlier Ting version (extraction {extraction})"),
        Some(v) => format!("Ting v{} (extraction {extraction})", v.strip_prefix('v').unwrap_or(v)),
    }
}
