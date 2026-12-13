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

fn race(sync: &dyn FreshSync) -> mpsc::Receiver<Result<usize, FreshSyncError>> {
    let FreshSyncRace::StillRunning(answer) = sync.sync_racing(Path::new("/repo"), Duration::ZERO) else {
        panic!("a pending sync has no answer at the bound")
    };
    assert_eq!(answer.try_recv(), Err(mpsc::TryRecvError::Empty));
    answer
}

#[test]
fn delayed_answer() {
    for result in [Ok(0), Ok(7), Err(FreshSyncError::Failed("down".into()))] {
        let sync = Pending::default();
        let answer = race(&sync);
        sync.0.into_inner().unwrap().unwrap().send(result.clone()).unwrap();
        assert_eq!(answer.try_recv(), Ok(result));
    }
}

#[test]
fn disconnected() {
    let answer = race(&Pending::default());
    assert_eq!(answer.try_recv(), Err(mpsc::TryRecvError::Disconnected));
}
