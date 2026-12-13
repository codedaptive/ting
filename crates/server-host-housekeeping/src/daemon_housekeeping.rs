//! What the machine server keeps of its housekeeping and its pinned opener.

use super::pinned_engine::PinnedEngine;
use crate::engine::Engine;
use crate::housekeeping::{run_housekeeping_pass, HousekeepingTimer};
use crate::pinned_open::{root_is_pinned, PinnedOpener};
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

/// The machine server's housekeeping (fork 4fdda779 engine.ts:105-156), made by `DaemonHousekeeping::start`.
pub struct DaemonHousekeeping {
    /// Present only with a builder: it is what opens a pinned root.
    opener: Option<Arc<PinnedOpener>>,
    /// One housekeeping pass, as the timer runs it and `Daemon::housekeeping_tick` runs it on demand.
    pass: Arc<dyn Fn() + Send + Sync>,
    /// None when CCTING_HOUSEKEEPING_INTERVAL_MS is 0.
    timer: Option<HousekeepingTimer>,
}

impl DaemonHousekeeping {
    /// Release vanished indexes, then schedule a pass to open pinned projects.
    pub fn tick(&self) {
        (self.pass)();
    }

    /// Wait for the current pinned pass, or run one when none is in progress.
    pub fn pinned_pass(&self) {
        if let Some(opener) = &self.opener {
            opener.pass();
        }
    }

    /// Stop the opener before stopping the timer that schedules it.
    pub fn stop(&self) {
        if let Some(opener) = &self.opener {
            opener.stop();
        }
        if let Some(timer) = &self.timer {
            timer.stop();
        }
    }

    /// Wires the machine server's engine to the registry under `state_dir` and starts its housekeeping:
    /// - the table's pin check, `root_is_pinned`, so the idle release never closes a pinned root (set once: an
    ///   engine whose check is already set, as the machine server's engine from `serve` is, keeps that one);
    /// - with a builder, the pinned opener, its first pass on a thread of its own (not waited for, so the server
    ///   listens without waiting on a registry read or a builder hold);
    /// - the housekeeping timer, one pass `every` (None: no timer): release the held roots whose index is gone,
    ///   then, with a builder, the idle release (a root unpinned since it was opened gets no call to close it)
    ///   and an opener pass on a thread of its own, so a pin made meanwhile is opened and a slow hold never
    ///   delays the next tick.
    pub fn start(state_dir: &Path, engine: &Arc<Engine>, every: Option<Duration>) -> DaemonHousekeeping {
        let registry = state_dir.to_path_buf();
        // On the machine server `serve_engine` has usually set this same predicate already, so this set returns
        // false and changes nothing; an engine built without one gets it here.
        engine.projects.set_pin_check(Arc::new(move |root: &Path| root_is_pinned(&registry, root)));
        let opener = engine.builder.as_ref().map(|_| {
            let deps = PinnedEngine { engine: engine.clone(), state_dir: state_dir.to_path_buf() };
            Arc::new(PinnedOpener::new(Arc::new(deps)))
        });
        if let Some(opener) = &opener {
            spawn_pass(opener);
        }
        let pass = housekeeping_pass(engine.clone(), opener.clone());
        let timer = HousekeepingTimer::start(every, pass.clone());
        DaemonHousekeeping { opener, pass, timer }
    }
}

/// The pass the timer runs: the release of vanished roots, then, with an opener, the idle release and an opener
/// pass.
fn housekeeping_pass(engine: Arc<Engine>, opener: Option<Arc<PinnedOpener>>) -> Arc<dyn Fn() + Send + Sync> {
    Arc::new(move || match &opener {
        Some(opener) => run_housekeeping_pass(
            &engine.projects,
            Some(&|| {
                engine.projects.close_idle(Instant::now());
                spawn_pass(opener);
            }),
        ),
        None => run_housekeeping_pass(&engine.projects, None),
    })
}

/// One opener pass on a thread nobody joins: it can wait on the builder's `ensure` for as long as that takes.
fn spawn_pass(opener: &Arc<PinnedOpener>) {
    let opener = opener.clone();
    std::thread::spawn(move || opener.pass());
}
