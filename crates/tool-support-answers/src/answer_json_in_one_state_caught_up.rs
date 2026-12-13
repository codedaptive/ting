//! `answer_json_in_one_state_caught_up`: a tool's JSON answer read in one state of the index, caught up once first
//! when the read used a stale file.
//! No sibling test: it reads a real store. The Xiu integration tests prove it through references, reachable,
//! orphaned-by and inline-check: crates/tessera/tests/tools/xiu_references.rs
//! (`zit_xiu_references_stale_file_omits_places` among them), xiu_reachable.rs, xiu_orphaned_by.rs and
//! xiu_inline_check.rs.

use ::server_core::protocol::{FreshSync, ToolResult};

use crate::one_state_answer::OneStateAnswer;
use crate::one_state_json::one_state_json;
use crate::read_caught_up::read_caught_up;
use tool_support_project::IndexedProject;

/// `read`'s answer as `read_caught_up` reads it (one state of the index, caught up once when it used a stale file
/// and `fresh_sync` is lent; SPEC-codegraph-server rules 54 and 55), as `one_state_json` gives it. A layer not caught
/// up over its base's new revision answers the catch-up guidance object (`stale_layer_answer`) with the `not-run`
/// completeness, since its callers (references, reachable, orphaned-by, and inline-check when it lists call sites)
/// are answers rule 45 names; a store error is
/// the `tool_failure` `read_one_state` gives.
pub fn answer_json_in_one_state_caught_up(
    project: &IndexedProject,
    fresh_sync: Option<&dyn FreshSync>,
    read: impl FnMut(&IndexedProject) -> OneStateAnswer,
) -> ToolResult {
    match read_caught_up(project, true, fresh_sync, read) {
        Ok((outcome, stale)) => one_state_json(outcome, &stale),
        Err(failure) => failure,
    }
}
