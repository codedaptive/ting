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
        let host = self.host.clone();
        let http = lock_ignoring_poison(&self.http)
            .as_ref()
            .map(|listener| (listener.connections(), listener.shared()));
        let state_dir = self.lock.state_dir.clone();
        let idle_exit = self.idle_exit.clone();
        std::thread::spawn(move || {
            let activity = &host.handler.activity;
            let mut last_activity = activity.load(Ordering::SeqCst);
            let mut clients_empty_since = Some(now());
            loop {
                tick();
                if host.is_stopping() {
                    return;
                }
                let current = now();
                let http_clients = http.as_ref().map_or(0, |(connections, shared)| {
                    let tcp = lock_ignoring_poison(connections).len();
                    tcp + shared.sessions.live_count(current)
                });
                let sockets = host.client_count();
                let observed = activity.load(Ordering::SeqCst);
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
                    let mut recorded = lock_ignoring_poison(&idle_exit);
                    if recorded.is_none() && !host.is_stopping() {
                        *recorded = Some(reason);
                    }
                    return;
                }
            }
        });
    }
}
