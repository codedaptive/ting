//! A running machine server.

use super::daemon_housekeeping::DaemonHousekeeping;
use super::{ClientEntry, ServerLock};
use crate::engine::Engine;
use crate::http::HttpListener;
use crate::maintenance::MaintenanceTimer;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

/// The machine server of one state dir (spec item 1), started with `Daemon::start`: it holds the lock, listens
/// on its socket and, for MCP over HTTP, on its recorded 127.0.0.1 port, and serves every connection with a
/// session of its own over one shared `engine`, so every client on the machine is served by one process and
/// one open-project table. The detached process calls `stop` after long idle,
/// SIGTERM, SIGINT or an install change.
pub struct Daemon {
    /// The socket it listens on (the first usable candidate).
    pub socket_path: PathBuf,
    /// Its lock file, holding `lock`.
    pub pid_file: PathBuf,
    /// The record it published in the lock file.
    pub lock: ServerLock,
    /// What its sessions share: the tools and the open projects.
    pub engine: Arc<Engine>,
    /// The recorded loopback port. Every successful start holds it.
    pub http_port: Option<u16>,
    pub(super) stopping: Arc<AtomicBool>,
    /// The first install change, read by the process's main thread to request a clean shutdown.
    pub(super) install_change: Arc<Mutex<Option<String>>>,
    /// Present only with a builder; stopped before clients and the engine.
    pub(super) maintenance: Option<MaintenanceTimer>,
    /// The housekeeping timer and, with a builder, the pinned opener; both stopped before clients and the engine.
    pub(super) housekeeping: DaemonHousekeeping,
    /// The connections being served, by number, with each client's hello once read, so `stop` and the
    /// dead-client sweep can close them.
    pub(super) clients: Arc<Mutex<HashMap<u64, ClientEntry>>>,
    /// The accept loop and the idle closer, joined by `stop`. The pinned opener's pass threads are not kept: a
    /// pass can wait on the builder's `ensure`, so `stop` never joins one.
    pub(super) threads: Mutex<Vec<JoinHandle<()>>>,
    /// The HTTP listener, when it listens; taken and stopped by `stop` before the engine.
    pub(super) http: Mutex<Option<HttpListener>>,
}
