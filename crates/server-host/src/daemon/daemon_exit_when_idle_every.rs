use super::{idle_exit_reason, lock_ignoring_poison, Daemon};
use std::path::Path;
use std::sync::atomic::Ordering;
use std::time::Instant;

impl Daemon {
    pub fn exit_when_idle_every(
        &self,
        mut tick: impl FnMut() + Send + 'static,
        now: impl Fn() -> Instant + Send + 'static,
        standing: bool,
        queue_empty: impl Fn() -> bool + Send + 'static,
    ) {
        let clients = self.clients.clone();
        let activity = self.activity.clone();
        let http = lock_ignoring_poison(&self.http)
            .as_ref()
            .map(|listener| (listener.connections(), listener.shared()));
        let state_dir = self.lock.state_dir.clone();
        let stopping = self.stopping.clone();
        let stop_transition = self.install_change.clone();
        let idle_exit = self.idle_exit.clone();
        std::thread::spawn(move || {
            let mut last_activity = activity.load(Ordering::SeqCst);
            let mut clients_empty_since = Some(now());
            loop {
                tick();
                if stopping.load(Ordering::SeqCst) {
                    return;
                }
                let current = now();
                let http_clients = http.as_ref().map_or(0, |(connections, shared)| {
                    let tcp = lock_ignoring_poison(connections).len();
                    tcp + shared.sessions.live_count(current)
                });
                let (sockets, observed) = {
                    let clients = lock_ignoring_poison(&clients);
                    (clients.len(), activity.load(Ordering::SeqCst))
                };
                if sockets + http_clients > 0 {
                    clients_empty_since = None;
                } else if observed != last_activity {
                    clients_empty_since = Some(current);
                } else {
                    clients_empty_since.get_or_insert(current);
                }
                last_activity = observed;
                if let Some(reason) = idle_exit_reason(
                    current,
                    clients_empty_since,
                    queue_empty(),
                    Path::new(&state_dir).is_dir(),
                    standing,
                ) {
                    let _transition = lock_ignoring_poison(&stop_transition);
                    let mut recorded = lock_ignoring_poison(&idle_exit);
                    if recorded.is_none() && !stopping.load(Ordering::SeqCst) {
                        *recorded = Some(reason);
                    }
                    return;
                }
            }
        });
    }
}
