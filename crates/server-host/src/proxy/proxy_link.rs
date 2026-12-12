use super::{LinkState, PingClock};
use crate::protocol::Session;
use std::io::Write;
use std::sync::{Condvar, Mutex};
use std::thread::JoinHandle;

pub struct ProxyLink {
    pub(super) state: Mutex<LinkState>,
    pub(super) ping: Mutex<(u64, PingClock)>,
    pub(super) changed: Condvar,
    pub(super) out: Mutex<Box<dyn Write + Send>>,
    pub(super) local: Session,
    pub(super) offline_worker: Mutex<Option<JoinHandle<()>>>,
}
