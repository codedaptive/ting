use super::{IndexReaderOpener, ProjectOpener, ProjectOpenerIn, ProjectStamp, ProjectTable};
use std::path::Path;
use std::sync::{Arc, Condvar, Mutex, OnceLock};
use std::time::Duration;

pub struct OpenProjects {
    pub(super) opener: ProjectOpener,
    pub(super) opener_in: Option<ProjectOpenerIn>,
    pub(super) stamp: Option<ProjectStamp>,
    pub(super) index_reader: Option<IndexReaderOpener>,
    pub(super) idle: Option<Duration>,
    pub(super) table: Mutex<ProjectTable>,
    pub(super) changed: Condvar,
    pub(super) release_hook: Option<Arc<dyn Fn(&Path, Option<&str>) + Send + Sync>>,
    pub(super) open_hook: Option<Arc<dyn Fn(&Path) + Send + Sync>>,
    pub(super) pin_check: OnceLock<Arc<dyn Fn(&Path) -> bool + Send + Sync>>,
}
