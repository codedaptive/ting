//! `ServedHookEngine`: the real `HookEngine`, over the rebuild lock and the machine server's open-project table.

use std::path::Path;

use ::host_lock::writer::is_rebuild_in_progress_in;
use ::tool_protocol::Projects;

use cli_hook_api::HookEngine;
use cli_hook_api::HookIndex;
use std::sync::Arc;
use tool_protocol::ProjectHandle;

/// Answers from `rebuild.pid` in the request's data folder `folder` (`is_rebuild_in_progress_in`) and opens the
/// project at a root in that folder through the server's open-project table (`open_in`), so the hook reads the same
/// open index every other call of the server reads for that folder, and never opens one itself. `folder` is the
/// request's raw `CCTING_DIR`, None when unset. A root the table cannot open
/// is no index.
pub struct ServedHookEngine<'a> {
    pub index: fn(Arc<dyn ProjectHandle>) -> Box<dyn HookIndex<search_api::SegmentMatch>>,
    pub projects: &'a dyn Projects,
    pub folder: Option<&'a str>,
}

impl HookEngine<search_api::SegmentMatch> for ServedHookEngine<'_> {
    fn rebuild_in_progress(&self, root: &Path) -> bool {
        is_rebuild_in_progress_in(root, self.folder)
    }

    fn open(&self, root: &Path) -> Option<Box<dyn HookIndex<search_api::SegmentMatch>>> {
        let project = self.projects.open_in(root, self.folder).ok()?;
        Some((self.index)(project))
    }
}
