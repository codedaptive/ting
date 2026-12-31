use std::path::PathBuf;
use std::sync::Arc;

use super::{BuilderTimings, BuilderToServer, HousekeepingHook};
use crate::QueueClock;
use ::host_lock::fault_log::FaultLog;
use ::watch_sync::WatchSyncOptions;

#[derive(Clone)]
pub struct BuilderServiceOptions {
    pub worker: Option<super::WorkerCommand>,
    pub reservations: Arc<dyn super::WorkerReservations>,
    pub state_dir: PathBuf,
    pub send: Arc<dyn Fn(&BuilderToServer) + Send + Sync>,
    pub job_log: Arc<dyn Fn(&str) + Send + Sync>,
    pub log: Arc<dyn Fn(&str) + Send + Sync>,
    pub fault_log: Arc<dyn FaultLog>,
    pub watch_options: Arc<dyn Fn() -> WatchSyncOptions + Send + Sync>,
    pub env: Arc<dyn Fn(&str) -> Option<String> + Send + Sync>,
    pub home: Option<PathBuf>,
    pub timing: BuilderTimings,
    pub clock: Arc<dyn QueueClock>,
    pub housekeeping: Option<HousekeepingHook>,
}
