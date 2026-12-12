use super::{LinkState, LinkStatus, PingClock, ProxyLink};
use crate::protocol::Session;
use std::io::Write;
use std::time::{Duration, Instant};
use std::sync::mpsc::channel;
use std::sync::{Arc, Condvar, Mutex, Weak};

impl ProxyLink {
    pub fn new(local: Session, out: Box<dyn Write + Send>) -> Arc<ProxyLink> {
        Arc::new_cyclic(|weak: &Weak<ProxyLink>| {
            let (offline, queued) = channel::<String>();
            let link = weak.clone();
            let worker = std::thread::spawn(move || {
                for line in queued {
                    match link.upgrade() {
                        Some(link) => link.serve_offline(&line),
                        None => return,
                    }
                }
            });
            ProxyLink {
                state: Mutex::new(LinkState {
                    status: LinkStatus::Connecting,
                    pending: Vec::new(),
                    init_id: None,
                    inflight: Vec::new(),
                    init_line: None,
                    offline,
                    why: String::new(),
                    closed: false,
                }),
                ping: Mutex::new((0, PingClock::new(Duration::from_secs(10), Instant::now()))),
                changed: Condvar::new(),
                out: Mutex::new(out),
                local,
                offline_worker: Mutex::new(Some(worker)),
            }
        })
    }
}
