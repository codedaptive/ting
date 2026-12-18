// codechi:test rit
use std::io::Write;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde_json::{json, Value};

use super::client_rpc::client_rpc;
use super::client_shared::ClientShared;
use super::running_builder::RunningBuilder;
use super::BuilderClientOptions;
use ::builder::BuilderRequest;
use ::watch_sync::WatchSyncError;

#[derive(Clone, Default)]
struct Lines(Arc<Mutex<Vec<u8>>>);

impl Write for Lines {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

struct Broken;

impl Write for Broken {
    fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
        Err(std::io::Error::from(std::io::ErrorKind::BrokenPipe))
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// A client whose builder is up and writes to `stdin`; `up_wait` 1 ms.
fn up(stdin: Box<dyn Write + Send>) -> Arc<ClientShared> {
    let mut options = BuilderClientOptions::new("/nonexistent");
    options.timings.up_wait = Duration::from_millis(1);
    let shared = Arc::new(ClientShared::new(options));
    let mut state = shared.lock();
    state.child = Some(RunningBuilder { pid: 9, generation: 1, stdin: Some(Arc::new(Mutex::new(stdin))), started_at: Instant::now() });
    state.up = true;
    drop(state);
    shared
}

fn sync(id: u64) -> BuilderRequest {
    BuilderRequest::Sync { id, root: "/r".into(), folder: None }
}

#[test]
fn a_failed_write_without_an_exit_waits_for_the_rpc_timeout() {
    let shared = up(Box::new(Broken));
    let answer = client_rpc(&shared, sync, Some(Duration::from_millis(50)));
    assert_eq!(answer, Err(WatchSyncError::Failed("the index builder did not answer within 50 ms".into())));
    assert!(shared.lock().pending.is_empty());
}

mod integration {
    use super::*;

    #[test]
    fn the_request_goes_out_as_a_line_and_its_reply_is_the_answer() {
        let lines = Lines::default();
        let shared = up(Box::new(lines.clone()));
        let builder = shared.clone();
        let answering = std::thread::spawn(move || {
            let mut state = builder.lock();
            while !state.pending.contains_key(&1) {
                state = builder.wait(state, Duration::from_secs(10));
            }
            state.pending.insert(1, Some(Ok(Some(json!({ "filesChanged": 3 })))));
            drop(state);
            builder.notify();
        });
        assert_eq!(client_rpc(&shared, sync, None), Ok(Some(json!({ "filesChanged": 3 }))));
        answering.join().unwrap();
        let sent: Value = serde_json::from_slice(&lines.0.lock().unwrap()).unwrap();
        assert_eq!(sent, json!({ "op": "sync", "id": 1, "root": "/r" }));
        assert!(shared.lock().pending.is_empty(), "the answer is taken out");
    }

    #[test]
    fn a_builder_that_is_not_up_in_time_is_not_running() {
        let shared = up(Box::new(Lines::default()));
        shared.lock().up = false;
        assert_eq!(client_rpc(&shared, sync, None), Err(WatchSyncError::Failed("the index builder is not running".into())));
    }

    #[test]
    fn an_unanswered_request_fails_after_its_timeout() {
        let shared = up(Box::new(Lines::default()));
        let answer = client_rpc(&shared, sync, Some(Duration::from_millis(5)));
        assert_eq!(answer, Err(WatchSyncError::Failed("the index builder did not answer within 5 ms".into())));
        assert!(shared.lock().pending.is_empty());
    }
}
