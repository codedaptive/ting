//! The open-project table of one server.

use super::{ProjectOpener, ProjectOpenerIn, ProjectTable};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex, OnceLock};
use std::time::Duration;

/// The projects a server holds open, shared by all its sessions (spec item 2), one row per canonical root and data
/// folder (spec rule 39), so one root's indexes under two folder names never share a handle. A project is opened
/// on the first call that needs it (`open`, `open_in`), kept while it is used, and closed once it has gone unused
/// for the idle timeout (`close_idle`, run by `spawn_idle_closer`) unless the pin check calls its root pinned
/// (`set_pin_check`), or when a client asks (`release`, `release_in`, `release_fenced_in`), pinned
/// or not. There is no cap on how many are open: the idle close is the only bound, as in the fork.
pub struct OpenProjects {
    /// Resolves roots and indexes for the table and its sessions.
    pub(super) probe: Arc<dyn root_api::RootProbe>,
    /// Opens a project from the server's own data folder.
    pub(super) opener: ProjectOpener,
    /// Opens a project from another named data folder (`with_opener_in`); None: such opens are refused.
    pub(super) opener_in: Option<ProjectOpenerIn>,
    /// None: never close a project for being idle.
    pub(super) idle: Option<Duration>,
    pub(super) table: Mutex<ProjectTable>,
    /// Signalled when a waiter or the idle closer may act: a row change, a fence lifting, or close. So the idle closer
    /// re-reads its next deadline and an `open_in` held by a fence (`release_fenced_in`) looks again.
    pub(super) changed: Condvar,
    /// Told the root and folder key of each row the table lets go of (`with_release_hook_in`); None: nobody is
    /// told.
    pub(super) release_hook: Option<Arc<dyn Fn(&Path, Option<&str>) + Send + Sync>>,
    /// Told the canonical root before each open of a root the table does not hold in the server's own data
    /// folder, outside the table's lock (`with_open_hook`); None: nobody is told.
    pub(super) open_hook: Option<Arc<dyn Fn(&Path) + Send + Sync>>,
    /// Says whether a canonical root is pinned, so the idle close keeps it (`set_pin_check`); unset: no root
    /// is pinned.
    pub(super) pin_check: OnceLock<Arc<dyn Fn(&Path) -> bool + Send + Sync>>,
}

impl OpenProjects {
    /// An empty table that opens projects from the server's own data folder with `opener` and closes one unused
    /// for `idle` (None: never), with no opener for other folders (`with_opener_in` adds one), no release hook
    /// (`with_release_hook_in` adds one), no open hook (`with_open_hook` adds one) and no pin check
    /// (`set_pin_check` sets one).
    pub fn new(opener: ProjectOpener, idle: Option<Duration>) -> OpenProjects {
        OpenProjects {
            probe: Arc::new(crate::DiskRoots),
            opener,
            opener_in: None,
            idle,
            table: Mutex::new(ProjectTable::default()),
            changed: Condvar::new(),
            release_hook: None,
            open_hook: None,
            pin_check: OnceLock::new(),
        }
    }

    /// Use this checkout and index view for both table keys and session admission.
    pub fn with_root_probe(mut self, probe: Arc<dyn root_api::RootProbe>) -> Self {
        self.probe = probe;
        self
    }

    /// How long a project may go unused before it is closed; None for never.
    pub fn idle_timeout(&self) -> Option<Duration> {
        self.idle
    }

    /// The canonical root of each row held now, one entry per row, least recently used first; a root held under
    /// two data folders appears once per folder.
    pub fn roots(&self) -> Vec<PathBuf> {
        let table = self.table.lock().unwrap_or_else(|e| e.into_inner());
        table.rows.iter().map(|r| r.root.clone()).collect()
    }
}
