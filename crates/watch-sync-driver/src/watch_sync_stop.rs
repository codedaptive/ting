//! `WatchSync::stop`: end the watcher and the driver.

use super::driver_message::DriverMessage;
use super::WatchSync;

impl WatchSync {
    /// Ends the driver (after the sync it is running, if any; a queued one does not start) and then the watcher,
    /// waiting for both threads, and marks the state stopped and not re-armable, so nothing restarts a watcher
    /// without a driver. A degrade reason stays readable. Idempotent.
    pub fn stop(&mut self) {
        let _ = self.shared.messages.send(DriverMessage::Stop);
        if let Some(driver) = self.driver.take() {
            let _ = driver.join();
        }
        {
            let mut state = self.shared.state.lock().unwrap_or_else(|e| e.into_inner());
            state.stop();
        }
        let watcher = self.shared.watcher.lock().unwrap_or_else(|e| e.into_inner()).take();
        drop(watcher);
    }
}
