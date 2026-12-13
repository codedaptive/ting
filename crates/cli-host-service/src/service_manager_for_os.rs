//! `ServiceManager::for_os`: the service manager of an operating system.

use super::service_manager::ServiceManager;

impl ServiceManager {
    /// `os` is a `std::env::consts::OS` value: "macos" is launchd, "linux" is systemd, and any other (Windows) has
    /// no login service.
    pub fn for_os(os: &str) -> Option<ServiceManager> {
        match os {
            "macos" => Some(ServiceManager::Launchd),
            "linux" => Some(ServiceManager::Systemd),
            _ => None,
        }
    }
}
