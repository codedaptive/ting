//! `DaemonHousekeeping::start` (fork 4fdda779 engine.ts:105-156, :164-185, :197-201; daemon.ts:336).

use super::daemon_housekeeping::DaemonHousekeeping;
use super::pinned_engine::PinnedEngine;
use crate::engine::Engine;
use crate::housekeeping::{run_housekeeping_pass, HousekeepingTimer};
use crate::pinned_open::{root_is_pinned, PinnedOpener};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

impl DaemonHousekeeping {
    pub(super) fn start(state_dir: &Path, engine: &Arc<Engine>, every: Option<Duration>) -> DaemonHousekeeping {
        let registry = state_dir.to_path_buf();
        engine.projects.set_pin_check(Arc::new(move |root: &Path| root_is_pinned(&registry, root)));
        let opener = engine.builder.as_ref().map(|_| {
            let deps = PinnedEngine { engine: engine.clone(), state_dir: state_dir.to_path_buf() };
            Arc::new(PinnedOpener::new(Arc::new(deps)))
        });
        if let Some(opener) = &opener {
            spawn_pass(opener);
        }
        let pass = housekeeping_pass(engine.clone(), state_dir.to_path_buf(), opener.clone());
        let timer = HousekeepingTimer::start(every, pass.clone());
        DaemonHousekeeping { opener, pass, timer }
    }
}

fn housekeeping_pass(
    engine: Arc<Engine>,
    state_dir: PathBuf,
    opener: Option<Arc<PinnedOpener>>,
) -> Arc<dyn Fn() + Send + Sync> {
    Arc::new(move || match &opener {
        Some(opener) => run_housekeeping_pass(
            &engine.projects,
            Some(&state_dir),
            Some(&|| {
                engine.projects.close_idle(Instant::now());
                spawn_pass(opener);
            }),
        ),
        None => run_housekeeping_pass(&engine.projects, Some(&state_dir), None),
    })
}

/// One opener pass on a thread nobody joins: it can wait on the builder's `ensure` for as long as that takes.
fn spawn_pass(opener: &Arc<PinnedOpener>) {
    let opener = opener.clone();
    std::thread::spawn(move || opener.pass());
}
