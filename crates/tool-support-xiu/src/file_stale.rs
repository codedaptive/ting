//! `file_stale`: whether a file on disk is behind the index, read from its record now.
//!
//! It reads the index's store and a file on disk, so it has no unit test. The integration tests prove it:
//! `zit_xiu_references_stale_file_omits_places` (crates/tessera/tests/tools/xiu_references.rs) and
//! `zit_symbol_stale_caught_up` and `zit_symbol_stale_past_bound` (crates/tool-symbol/tests/tool_symbol/xiu_symbol.rs).

use tool_protocol::ProjectHandle;
use std::path::Path;
use tool_support_revision::is_stale;

/// `is_stale` of the file at `path` against the record the index holds for `rel` at this moment, so a check after a
/// catch-up sees what the sync wrote. A record the store cannot read counts as none: the file is stale.
pub fn file_stale(project: &dyn ProjectHandle, rel: &str, path: &Path) -> bool {
    let record = project.graph().file_by_path(rel).ok().flatten();
    is_stale(project.sources(), record.as_ref(), path)
}
