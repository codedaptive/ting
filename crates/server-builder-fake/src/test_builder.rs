//! Observe real requests, hold state, progress and job scheduling without starting a child.

use builder_protocol::{BuilderFreshness, EnsureOutcome, MaintenanceReport};
use index_data::{IndexProgress, IndexResult, ProjectKind, SyncResult};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::{atomic::{AtomicBool, AtomicUsize}, Mutex};

type Answer<T, E> = Option<Result<T, E>>;
type Hook = Option<Box<dyn Fn() + Send + Sync>>;
type RootHook = Option<Box<dyn Fn(&Path) + Send + Sync>>;

/// A builder that can hold roots, block jobs, report progress and record folder-specific calls.
pub struct RecordingBuilder<E, P> {
    pub(super) stopped: AtomicBool,
    pub(super) asked: Mutex<Vec<String>>,
    pub outcome: Mutex<Option<EnsureOutcome>>,
    pub fresh: Mutex<Option<BuilderFreshness>>,
    pub holds: Mutex<Vec<(PathBuf, PathBuf, Option<String>)>>,
    pub held: Mutex<HashSet<PathBuf>>,
    pub take_holds: bool,
    pub first_none: bool,
    pub before_ensure: Hook,
    pub on_release: RootHook,
    pub before_sync: Hook,
    pub answer: Answer<Option<SyncResult>, E>,
    pub not_held: Option<E>,
    pub paths: Answer<P, E>,
    pub path_requests: Mutex<Vec<(PathBuf, Vec<String>)>>,
    pub asked_in: Mutex<Vec<(&'static str, PathBuf, Option<String>)>>,
    pub registration: Answer<serde_json::Value, E>,
    pub registrations: Mutex<Vec<(PathBuf, String, ProjectKind)>>,
    pub calls: AtomicUsize,
    pub maintenance: Answer<MaintenanceReport, E>,
    pub before_maintenance: Hook,
    pub before_write: RootHook,
    pub build: Option<IndexResult>,
    pub progress: Vec<IndexProgress>,
    pub write_error: Option<E>,
    pub writes: Mutex<Vec<(&'static str, PathBuf, Option<String>, bool)>>,
}

impl<E, P> Default for RecordingBuilder<E, P> {
    fn default() -> Self {
        Self {
            stopped: Default::default(),
            asked: Default::default(),
            outcome: Default::default(),
            fresh: Default::default(),
            holds: Default::default(),
            held: Default::default(),
            take_holds: Default::default(),
            first_none: Default::default(),
            before_ensure: Default::default(),
            on_release: Default::default(),
            before_sync: Default::default(),
            answer: Default::default(),
            not_held: Default::default(),
            paths: Default::default(),
            path_requests: Default::default(),
            asked_in: Default::default(),
            registration: Default::default(),
            registrations: Default::default(),
            calls: Default::default(),
            maintenance: Default::default(),
            before_maintenance: Default::default(),
            before_write: Default::default(),
            build: Default::default(),
            progress: Default::default(),
            write_error: Default::default(),
            writes: Default::default(),
        }
    }
}
