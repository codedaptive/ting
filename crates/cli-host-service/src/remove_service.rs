//! `remove_service`: stop and unregister the login service install placed, and remove its file.

use cli_host_manifest::{file_has_digest, ManifestItem};
use cli_host_harness::InstallSystem;
use cli_host_files::remove_item;
use super::launchd_domain::launchd_domain;
use super::service_label::SERVICE_LABEL;
use super::service_manager::ServiceManager;
use super::systemd_unit_name::SYSTEMD_UNIT;
use std::io::Write;

/// A service file changed since install is left, the skip said on `out`, and nothing is stopped (Ok(false)). Else the
/// service is unloaded (launchd `bootout`; systemd `disable --now`; a failure means it was not loaded, and is said),
/// its file removed by `remove_item`, and systemd reloaded so it forgets the unit. A file already gone still has its
/// service unloaded. Returns `remove_item`'s answer: true when the file is now absent.
pub fn remove_service(
    manager: ServiceManager,
    item: &ManifestItem,
    system: &dyn InstallSystem,
    out: &mut dyn Write,
) -> Result<bool, String> {
    let path = &item.path;
    if std::fs::symlink_metadata(path).is_ok() && !file_has_digest(path, item.digest.as_deref())? {
        let _ = writeln!(out, "skipped {}: changed since install", path.display());
        return Ok(false);
    }
    let unloaded = match manager {
        ServiceManager::Launchd => system.run("launchctl", &["bootout", &format!("{}/{SERVICE_LABEL}", launchd_domain(system)?)]),
        ServiceManager::Systemd => system.run("systemctl", &["--user", "disable", "--now", SYSTEMD_UNIT]),
    };
    if let Err(why) = unloaded {
        let _ = writeln!(out, "the login service was not loaded: {why}");
    }
    let gone = remove_item(item, out)?;
    if manager == ServiceManager::Systemd {
        system.run("systemctl", &["--user", "daemon-reload"]).map_err(|why| format!("cannot reload systemd: {why}"))?;
    }
    Ok(gone)
}
