//! `ServiceManager`: which per-user service manager keeps the server running.

/// launchd (a LaunchAgent) on macOS, systemd (a user unit) on Linux.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ServiceManager {
    Launchd,
    Systemd,
}
