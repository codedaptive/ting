use super::HttpShared;
use std::collections::HashMap;
use std::net::TcpStream;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

pub struct HttpListener {
    pub port: u16,
    pub(super) shared: Arc<HttpShared>,
    pub(super) connections: Arc<Mutex<HashMap<u64, TcpStream>>>,
    pub(super) thread: Option<JoinHandle<()>>,
    pub(super) stopping: Arc<AtomicBool>,
}

impl HttpListener {
    pub(crate) fn has_connections(&self) -> bool {
        !crate::daemon::lock_ignoring_poison(&self.connections).is_empty()
    }
}
