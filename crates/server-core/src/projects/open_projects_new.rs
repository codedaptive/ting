use super::{OpenProjects, ProjectOpener, ProjectTable};
use std::sync::{Condvar, Mutex, OnceLock};
use std::time::Duration;

impl OpenProjects {
    pub fn new(opener: ProjectOpener, idle: Option<Duration>) -> OpenProjects {
        OpenProjects {
            opener,
            opener_in: None,
            stamp: None,
            status_registry: None,
            status_opener: None,
            status_read_bound: crate::deadline::resolve_status_deadline(None),
            index_reader: None,
            built_check: None,
            status_built_check: None,
            idle,
            table: Mutex::new(ProjectTable::default()),
            changed: Condvar::new(),
            release_hook: None,
            open_hook: None,
            pin_check: OnceLock::new(),
        }
    }
}
