//! `start_watcher`: (re)start the live watcher for a driver.

use super::driver_message::DriverMessage;
use super::driver_shared::DriverShared;
use watcher_runtime::FileWatcher;
use watcher_events::WatchStartError;

/// Starts the watcher on the driver's root with its options (hooks in place), each change set sent to the driver's
/// inbox. Sending never blocks the watcher's thread; once the driver is gone the change set is dropped.
pub(super) fn start_watcher(shared: &DriverShared) -> Result<FileWatcher, WatchStartError> {
    let messages = shared.messages.clone();
    FileWatcher::start(&shared.root, shared.options.watch.clone(), move |changes| {
        let _ = messages.send(DriverMessage::Changes(changes));
    })
}
