use super::daemon_housekeeping::DaemonHousekeeping;
use super::{ClientEntry, ServerLock};
use crate::engine::Engine;
use crate::http::HttpListener;
use crate::maintenance::MaintenanceTimer;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

pub struct Daemon {
    pub socket_path: PathBuf,
    pub pid_file: PathBuf,
    pub lock: ServerLock,
    pub engine: Arc<Engine>,
    pub http_port: Option<u16>,
    pub(super) stopping: Arc<AtomicBool>,
    pub(super) install_change: Arc<Mutex<Option<String>>>,
    pub(super) idle_exit: Arc<Mutex<Option<&'static str>>>,
    pub(super) maintenance: Option<MaintenanceTimer>,
    pub(super) housekeeping: DaemonHousekeeping,
    pub(super) activity: Arc<AtomicU64>,
    pub(super) clients: Arc<Mutex<HashMap<u64, ClientEntry>>>,
    pub(super) threads: Mutex<Vec<JoinHandle<()>>>,
    pub(super) http: Mutex<Option<HttpListener>>,
}
