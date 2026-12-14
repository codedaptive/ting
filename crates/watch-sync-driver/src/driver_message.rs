//! `DriverMessage`: what reaches the driver's thread.

use watcher_bursts::ChangeSet;

/// From the watcher's thread (a change set) or the handle (a re-arm's wake-up, a stop).
pub(super) enum DriverMessage {
    Changes(ChangeSet),
    /// Look for due work now: a re-arm has owed a full sync.
    Wake,
    Stop,
}
