//! `WatchState::install`: put the initial watches in place.

use notify::RecursiveMode;

use super::classify_watch_error::classify_watch_error;
use super::degrade_reasons::exhaustion_reason;
use super::watch_error_kind::WatchErrorKind;
use super::watch_state::WatchState;
use super::WatchStartError;

impl WatchState {
    /// Starts a recursive stream where the OS supports it, then adds linked or per-folder watches.
    /// Exhaustion at either step degrades the watcher. Other errors on the root fail the start.
    pub fn install(
        &mut self,
        watcher: notify::Result<Box<dyn notify::Watcher + Send>>,
    ) -> Result<(), WatchStartError> {
        let installed = watcher.and_then(|mut watcher| {
            if self.recursive {
                watcher.watch(&self.root, RecursiveMode::Recursive)?;
            }
            Ok(watcher)
        });
        self.watcher = Some(match installed {
            Ok(watcher) => watcher,
            Err(error) if classify_watch_error(&error) == WatchErrorKind::Exhausted => {
                let reason = exhaustion_reason();
                self.degrade(&reason);
                return Err(WatchStartError::Degraded(reason));
            }
            Err(error) => return Err(WatchStartError::Failed(error.to_string())),
        });
        self.refresh_tree();
        if let Some(reason) = self.shared.degraded.lock().unwrap_or_else(|e| e.into_inner()).clone() {
            return Err(WatchStartError::Degraded(reason));
        }
        if !self.recursive && !self.watched.contains_key(&self.root) {
            return Err(WatchStartError::Failed(format!("could not watch {}", self.root.display())));
        }
        Ok(())
    }
}
