use crate::handle_request::{handle_request, reply};
use crate::service::BuilderService;
use builder_protocol::{BuilderRequest, BuilderToServer};
use builder_queue::QueueState;
use std::sync::mpsc::Receiver;
use watch_sync_errors::WatchSyncError;

impl BuilderService {
    /// Runs `request` on this thread and sends its one reply through `send` (see `handle_request`). An `ensure`
    /// waits at most the open wait for its hold; `caughtUp`, `sync` and `syncPaths` wait for their jobs.
    pub fn handle(&self, request: BuilderRequest) {
        handle_request(&self.shared, request);
    }
}

impl BuilderService {
    /// Reads request lines from `lines` until every sender is gone, each answered on a thread of its own (a `sync`
    /// that waits for its job must not hold up an `ensure` behind it, as the fork's handler interleaves them), then
    /// waits for the requests still running. A line that is not a request is answered with an error when it carries
    /// a numeric `id` (the fork's `unknown builder request`), and only logged when it does not.
    pub fn serve(&self, lines: Receiver<String>) {
        let mut running = Vec::new();
        for line in lines {
            match BuilderRequest::from_line(&line) {
                Ok(request) => {
                    let shared = self.shared.clone();
                    match std::thread::Builder::new()
                        .name("tessera-builder-request".into())
                        .spawn(move || handle_request(&shared, request))
                    {
                        Ok(handle) => running.push(handle),
                        Err(e) => self.shared.log(&format!("could not start a builder request thread: {e}")),
                    }
                }
                Err(error) => match request_id(&line) {
                    Some(id) => {
                        let error = WatchSyncError::Failed(format!("unknown builder request: {error}"));
                        (self.shared.options.send)(&BuilderToServer::Reply(reply(id, Err(error))));
                    }
                    None => self.shared.log(&format!("unreadable builder request: {error}")),
                },
            }
            running.retain(|handle| !handle.is_finished());
        }
        for handle in running {
            let _ = handle.join();
        }
    }
}

/// The numeric `id` of a JSON object line, if it has one.
fn request_id(line: &str) -> Option<u64> {
    serde_json::from_str::<serde_json::Value>(line.trim()).ok()?.get("id")?.as_u64()
}

impl BuilderService {
    /// The running job and the waiting jobs in lease order, for status and tests.
    pub fn queue_state(&self) -> QueueState {
        self.shared.lock().queue.state()
    }
}
