// codechi:test rit
use super::catch_up;
use crate::checkpoint::{BudgetedSync, FreshBudget};
use crate::project::test_project::TestProject;
use ::server_core::projects::ProjectHandle;
use ::server_core::protocol::{FreshSync, FreshSyncError};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

struct RecordingSync {
    calls: Mutex<Vec<(PathBuf, Duration)>>,
    fails: bool,
}

impl FreshSync for RecordingSync {
    fn sync_now(&self, _root: &Path) -> Result<usize, FreshSyncError> {
        panic!("catch_up must use sync_within")
    }

    fn sync_within(&self, root: &Path, within: Duration) -> Result<usize, FreshSyncError> {
        self.calls
            .lock()
            .unwrap()
            .push((root.to_path_buf(), within));
        if self.fails {
            Err(FreshSyncError::NoBuilder)
        } else {
            Ok(1)
        }
    }
}

#[test]
fn catch_up_syncs_the_root_once_and_swallows_a_sync_error() {
    let test_project = TestProject::new("catch-up", &[], false);
    let project = test_project.open();
    let cases = [
        ("sync succeeds", false, FreshBudget::start(30_000), true),
        (
            "sync error swallowed",
            true,
            FreshBudget::start(30_000),
            true,
        ),
        (
            "partly spent",
            false,
            FreshBudget {
                started: Instant::now().checked_sub(Duration::from_secs(10)).unwrap(),
                total_ms: 30_000,
            },
            true,
        ),
        (
            "budget spent",
            false,
            FreshBudget {
                started: Instant::now().checked_sub(Duration::from_secs(2)).unwrap(),
                total_ms: 1_000,
            },
            false,
        ),
    ];
    for (name, fails, budget, should_sync) in cases {
        let sync = RecordingSync {
            calls: Mutex::new(Vec::new()),
            fails,
        };
        let remaining = (budget.started + Duration::from_millis(budget.total_ms))
            .saturating_duration_since(Instant::now());
        catch_up(
            &project,
            BudgetedSync {
                sync: &sync,
                budget,
            },
        );
        let calls = sync.calls.lock().unwrap();
        assert_eq!(calls.len(), usize::from(should_sync), "{name}");
        if should_sync {
            assert_eq!(calls[0].0.as_path(), project.root(), "{name}");
            assert!(calls[0].1 > Duration::ZERO, "{name}");
            assert!(
                calls[0].1 <= remaining,
                "{name}: sync bound {:?} exceeds {remaining:?} remaining",
                calls[0].1
            );
        }
    }
}
