//! `OpenProjects::open_in`.

use super::open_projects_folder_key::folder_key;
use super::{OpenProject, OpenProjects, ProjectTable};
use tool_protocol::{ProjectHandle, Projects};
use vcs_worktree::canonical_with_missing_tail;
use std::path::Path;
use std::sync::{Arc, MutexGuard};
use std::time::Instant;
use crate::anchor::server_data_folder;

/// The answer to an open once `close_all` has run.
const SHUTTING_DOWN: &str = "The server is shutting down.";

impl Projects for OpenProjects {
    fn select_index(&self, path: &Path, has_builder: bool) -> Option<std::path::PathBuf> {
        crate::anchor::select_index_root_for_call(path, has_builder)
    }

    fn admission(&self, anchor: &tool_protocol::RepoAnchor, root: &Path) -> Option<String> {
        server_core_anchor::anchor::index_root_admission(anchor, root)
    }

    fn data_folder(&self) -> Option<String> {
        server_data_folder()
    }

    fn mismatch(&self, path: &Path, root: &Path) -> Option<graph_data::WorktreeIndexMismatch> {
        repo_state_worktrees::detect_worktree_index_mismatch(&shared_git::default_vcs(), path, root)
    }

    /// The project at `root` (any spelling) from the data folder a request names (`folder`, its raw
    /// `CCTING_DIR`; None when unset), opened now if the table does not hold it, and marked used now. Rows are
    /// keyed by canonical root and `folder_key`: the server's own folder opens with the table's opener, another
    /// folder with its opener for other folders (`with_opener_in`), refused when it has none. Opens run under the
    /// table's lock, so two sessions racing on a first call never open one project twice. With an open hook
    /// (`with_open_hook`), a root the table does not hold in the server's own folder is first told to the hook
    /// with the lock let go, then the lock is taken again and the table read again: a session that opened the
    /// root meanwhile is used. While `release_fenced_in` fences the root and folder, this waits for the fence to
    /// lift before it opens or uses anything, each time it takes the lock. `Err` is the opener's message, the
    /// refusal, or the shutdown text once `close_all` has run (also while waiting on a fence).
    fn open_in(
        &self,
        root: &Path,
        folder: Option<&str>,
    ) -> Result<Arc<dyn ProjectHandle>, String> {
        let root = canonical_with_missing_tail(root);
        let key = folder_key(&root, folder);
        let mut table = self.unfenced_table(&root, key.as_deref())?;
        if let (Some(hook), None) = (&self.open_hook, &key) {
            if !table.rows.iter().any(|r| r.root == root && r.folder.is_none()) {
                drop(table);
                hook(&root);
                table = self.unfenced_table(&root, key.as_deref())?;
            }
        }
        let row = match table.rows.iter().position(|r| r.root == root && r.folder == key) {
            Some(i) => table.rows.remove(i),
            None => OpenProject {
                handle: self.open_new(&root, key.as_deref())?,
                root,
                folder: key,
                used_at: Instant::now(),
                pinned: false,
            },
        };
        let handle = row.handle.clone();
        // A use clears the recorded pin rather than keeping it: the row's next deadline then wakes the idle
        // closer, which asks the check again, so a root unpinned since it was last asked still closes on time.
        table.rows.push(OpenProject {
            used_at: Instant::now(),
            pinned: false,
            ..row
        });
        self.changed.notify_all();
        Ok(handle)
    }

    /// The project at `root` (any spelling) from the server's own data folder (the process's `CCTING_DIR`),
    /// as `open_in` gives it: the row keyed by its canonical root and the server's folder, opened now with the
    /// table's opener if the table does not hold it, and marked used now.
    fn open(&self, root: &Path) -> Result<Arc<dyn ProjectHandle>, String> {
        self.open_in(root, server_data_folder().as_deref())
    }
}

impl OpenProjects {
    /// The table, locked, once no fence holds the canonical `root` in the folder `key`: it waits on `changed`,
    /// which lifting a fence signals. `Err` is the shutdown text once `close_all` has run.
    fn unfenced_table(
        &self,
        root: &Path,
        key: Option<&str>,
    ) -> Result<MutexGuard<'_, ProjectTable>, String> {
        let mut table = self.table.lock().unwrap_or_else(|e| e.into_inner());
        loop {
            if table.closed {
                return Err(SHUTTING_DOWN.to_string());
            }
            if !table.fences.iter().any(|(r, k)| r == root && k.as_deref() == key) {
                return Ok(table);
            }
            table = self.changed.wait(table).unwrap_or_else(|e| e.into_inner());
        }
    }

    /// A new handle on the project at the canonical `root` from the folder `key` names (None: the server's own).
    fn open_new(&self, root: &Path, key: Option<&str>) -> Result<Arc<dyn ProjectHandle>, String> {
        match (key, &self.opener_in) {
            (None, _) => (self.opener)(root),
            (Some(name), Some(opener_in)) => opener_in(root, name),
            (Some(name), None) => Err(format!(
                "This server cannot open an index in the folder {name}."
            )),
        }
    }
}
