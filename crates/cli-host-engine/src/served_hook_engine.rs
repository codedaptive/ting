//! `ServedHookEngine`: the real `HookEngine`, over the rebuild lock and the machine server's open-project table.

use std::any::Any;
use std::path::Path;
use std::sync::Arc;

use ::host_lock::writer::is_rebuild_in_progress_in;
use ::server_core::projects::OpenProjects;
use ::tool_support::project::IndexedProject;

use cli_host_injection::HookEngine;
use cli_host_injection::HookIndex;
use cli_host_hook_index::IndexedHookIndex;

/// Answers from `rebuild.pid` in the request's data folder `folder` (`is_rebuild_in_progress_in`) and opens the
/// project at a root in that folder through the server's open-project table (`open_in`), so the hook reads the same
/// open index every other call of the server reads for that folder, and never opens one itself. `folder` is the
/// request's raw `CCTING_DIR`, None when unset. A root the table cannot open, or holds as another kind of project,
/// is no index.
pub struct ServedHookEngine<'a> {
    pub projects: &'a OpenProjects,
    pub folder: Option<&'a str>,
}

impl HookEngine for ServedHookEngine<'_> {
    fn rebuild_in_progress(&self, root: &Path) -> bool {
        is_rebuild_in_progress_in(root, self.folder)
    }

    fn open(&self, root: &Path) -> Option<Box<dyn HookIndex>> {
        let handle: Arc<dyn Any + Send + Sync> = self.projects.open_in(root, self.folder).ok()?;
        let project = Arc::downcast::<IndexedProject>(handle).ok()?;
        Some(Box::new(IndexedHookIndex { project }))
    }
}
