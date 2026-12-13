//! `service_path`: where the login service's file goes.

use super::service_label::SERVICE_LABEL;
use super::service_manager::ServiceManager;
use super::systemd_unit_name::SYSTEMD_UNIT;
use std::path::{Path, PathBuf};

/// launchd: `<home>/Library/LaunchAgents/com.codedaptive.ccting.plist`. systemd: `<config>/systemd/user/ccting.service`,
/// where `<config>` is `xdg_config_home` when it is set, non-empty and absolute (the XDG rule: a relative value is
/// ignored), else `<home>/.config`.
pub fn service_path(manager: ServiceManager, home: &Path, xdg_config_home: Option<&str>) -> PathBuf {
    match manager {
        ServiceManager::Launchd => home.join("Library/LaunchAgents").join(format!("{SERVICE_LABEL}.plist")),
        ServiceManager::Systemd => {
            let config = xdg_config_home.map(PathBuf::from).filter(|dir| dir.is_absolute()).unwrap_or_else(|| home.join(".config"));
            config.join("systemd/user").join(SYSTEMD_UNIT)
        }
    }
}
