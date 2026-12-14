use tool_protocol::ProjectHandle;
use crate::{search_stage, GrepOptions, RawSearchResult};
use tool_support_hits::GrepError;

/// Port of grep-core.ts `searchIndexText`: search and cap current hits without freshness or symbol lookups.
pub fn search_index_text(
    project: &dyn ProjectHandle,
    pattern: &str,
    opts: &GrepOptions,
) -> Result<RawSearchResult, GrepError> {
    let (raw, _) = search_stage(project, pattern, opts)?;
    Ok(raw)
}
