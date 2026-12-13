//! A server can hand a still-running sync back to the caller without losing its eventual answer.

use std::path::Path;
use std::sync::{mpsc, Mutex};
use std::time::Duration;
use tool_protocol::{FreshSync, FreshSyncError, FreshSyncRace};

#[derive(Default)]
struct Pending(Mutex<Option<mpsc::Sender<Result<usize, FreshSyncError>>>>);

impl FreshSync for Pending {
    fn sync_now(&self, _: &Path) -> Result<usize, FreshSyncError> {
        panic!("a delayed reply must not start a second sync")
    }

    fn sync_racing(&self, _: &Path, within: Duration) -> FreshSyncRace {
        assert_eq!(within, Duration::ZERO);
        let (sender, receiver) = mpsc::channel();
        *self.0.lock().unwrap() = Some(sender);
        FreshSyncRace::StillRunning(receiver)
    }
}

#[test]
fn delayed_answer() {
    for result in [Ok(0), Ok(7), Err(FreshSyncError::Failed("down".into()))] {
        let sync = Pending::default();
        let answer = tool_protocol::contracts::fresh_sync::pending(&sync, Path::new("/repo"), Duration::ZERO);
        sync.0.into_inner().unwrap().unwrap().send(result.clone()).unwrap();
        assert_eq!(answer.try_recv(), Ok(result));
    }
}

#[test]
fn disconnected() {
    let answer = tool_protocol::contracts::fresh_sync::pending(&Pending::default(), Path::new("/repo"), Duration::ZERO);
    assert_eq!(answer.try_recv(), Err(mpsc::TryRecvError::Disconnected));
}
