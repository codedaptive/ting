//! The background timer owns its window and the handle used to join or abandon it.

use super::MaintenanceWindow;
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::Duration;

/// Background polling thread and its stoppable maintenance window.
pub struct MaintenanceTimer {
    pub(super) window: Arc<MaintenanceWindow>,
    pub(super) thread: Mutex<Option<JoinHandle<()>>>,
}

impl MaintenanceTimer {
    /// `longest_wait` bounds how long a wall-clock jump goes unnoticed, not how late a due window runs.
    pub fn start(window: MaintenanceWindow, longest_wait: Duration) -> MaintenanceTimer {
        let window = Arc::new(window);
        let worker = window.clone();
        let thread = std::thread::spawn(move || loop {
            worker.poll();
            let Some(delay) = worker.next_check_in() else {
                return;
            };
            let state = worker.state.lock().unwrap_or_else(|e| e.into_inner());
            if state.stopped {
                return;
            }
            drop(worker.changed
                .wait_timeout(state, Duration::from_millis(delay).min(longest_wait))
                .unwrap_or_else(|e| e.into_inner()));
        });
        MaintenanceTimer { window, thread: Mutex::new(Some(thread)) }
    }

    /// A detached RPC records nothing after it returns. Stopping the builder remains its owner's job.
    pub fn stop(&self) {
        let mut state = self.window.state.lock().unwrap_or_else(|e| e.into_inner());
        state.stopped = true;
        self.window.changed.notify_all();
        let running = state.running;
        drop(state);
        if let Some(thread) = self.thread.lock().unwrap_or_else(|e| e.into_inner()).take() {
            if !running {
                let _ = thread.join();
            }
        }
    }
}
