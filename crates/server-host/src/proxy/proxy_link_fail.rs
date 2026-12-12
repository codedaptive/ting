use super::{LinkState, LinkStatus, ProxyLink};
use std::sync::MutexGuard;

impl ProxyLink {
    pub fn fail(&self, why: &str) {
        self.fail_locked(self.state.lock().unwrap_or_else(|e| e.into_inner()), why);
    }

    pub(super) fn fail_locked(&self, mut state: MutexGuard<'_, LinkState>, why: &str) {
        if state.closed {
            return;
        }
        state.why = why.to_string();
        if matches!(state.status, LinkStatus::Failed) {
            return;
        }
        if let LinkStatus::Ready(stream, _) = &state.status {
            let _ = stream.shutdown(std::net::Shutdown::Both);
        }
        state.status = LinkStatus::Failed;
        self.changed.notify_all();
        let mut lines = std::mem::take(&mut state.pending);
        lines.extend(
            std::mem::take(&mut state.inflight)
                .into_iter()
                .map(|(_, l)| l),
        );
        for line in lines {
            let _ = state.offline.send(line);
        }
        drop(state);
        eprintln!("[Ting MCP] {why} Calls get this error until a server serves the session.");
    }
}
