use super::{
    BuiltCheck, IndexReaderOpener, ProjectOpener, ProjectOpenerIn, ProjectStamp, ProjectTable, StatusBuiltCheck, StatusOpener,
};
use std::path::Path;
use std::sync::{Arc, Condvar, Mutex, OnceLock};
use std::time::Duration;

pub struct OpenProjects {
    pub(super) opener: ProjectOpener,
    pub(super) opener_in: Option<ProjectOpenerIn>,
    pub(super) stamp: Option<ProjectStamp>,
    pub(super) status_registry: Option<super::StatusRegistryState>,
    pub(super) status_opener: Option<StatusOpener>,
    pub(super) status_read_bound: Duration,
    pub(super) index_reader: Option<IndexReaderOpener>,
    pub(super) built_check: Option<BuiltCheck>,
    pub(super) status_built_check: Option<StatusBuiltCheck>,
    pub(super) idle: Option<Duration>,
    pub(super) table: Mutex<ProjectTable>,
    pub(super) changed: Condvar,
    pub(super) release_hook: Option<Arc<dyn Fn(&Path, Option<&str>) + Send + Sync>>,
    pub(super) open_hook: Option<Arc<dyn Fn(&Path, Option<&str>) + Send + Sync>>,
    pub(super) pin_check: OnceLock<Arc<dyn Fn(&Path) -> bool + Send + Sync>>,
}
