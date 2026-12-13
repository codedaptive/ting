//! `register_service`: stop a detached server, then record, write and start the login service that keeps the one server running.

use cli_host_manifest::{content_digest, create_dirs, file_has_digest, InstallManifest, ItemKind, ManifestItem, record_item, recorded_item};
use cli_host_harness::InstallSystem;
use super::launchd_domain::launchd_domain;
use super::launchd_plist::launchd_plist;
use super::service_label::SERVICE_LABEL;
use super::service_manager::ServiceManager;
use super::systemd_unit::systemd_unit;
use super::systemd_unit_name::SYSTEMD_UNIT;
use ::shared::PROGRAM_NAME;
use std::io::Write;
use std::path::Path;

/// Stops a detached server of `state_dir` that answers its hello, then records `manager`'s service file at `path` for
/// `binary` serving `state_dir` as a Service item (its command is the binary, its digest the text's), writes it, and
/// starts the service. A `binary` or `state_dir` with a control character (a newline included) is refused before
/// anything runs or is written, since a systemd unit reads each path from one line and an XML plist cannot carry
/// most control characters. A file at `path` that install did not record as a Service, or changed since, is left and
/// the skip said on `out` (Ok, nothing stopped or started). When the running server cannot be stopped, nothing is
/// written or started: a service started beside a server holding the lock would restart in a loop. The stop comes
/// before the write for the same reason: a service file left after a refused stop would start that loop at the next
/// login. When the record, the write or the start fails after a stop, the stopped server stays down until a `ccting`
/// command or a `serve --mcp` session starts it, and the error names its pid. The item is recorded before its file is
/// written, so a written file is always recorded: a failed record leaves no service file (the directories created for
/// it stay, recorded), and a failed write leaves the item recorded with the text's digest, so uninstall removes what
/// is at `path` only if it holds that text, and says it left anything else.
pub fn register_service(
    manager: ServiceManager,
    path: &Path,
    binary: &Path,
    state_dir: &Path,
    system: &dyn InstallSystem,
    manifest: &mut InstallManifest,
    out: &mut dyn Write,
) -> Result<(), String> {
    if let Some(named) = [binary, state_dir].into_iter().find(|named| named.to_string_lossy().chars().any(char::is_control)) {
        return Err(format!(
            "cannot register the login service: {named:?} has a control character, and a systemd unit reads each path from one line and an XML plist cannot carry most control characters"
        ));
    }
    let recorded = recorded_item(manifest, ItemKind::Service, path).and_then(|item| item.digest.as_deref());
    if std::fs::symlink_metadata(path).is_ok() && !file_has_digest(path, recorded).unwrap_or(false) {
        let _ = writeln!(out, "skipped the login service: {} is there and install did not write it", path.display());
        return Ok(());
    }
    let stopped = system
        .stop_server(state_dir)
        .map_err(|why| format!("cannot stop the detached server, so the login service was not registered: {why}"))?;
    if let Some(pid) = stopped {
        let _ = writeln!(out, "stopped the detached server (pid {pid}) so the login service runs the one server");
    }
    let after_stop = |why: String| match stopped {
        Some(pid) => format!("{why}; the server install stopped (pid {pid}) stays down until a {PROGRAM_NAME} command or a serve --mcp session starts it"),
        None => why,
    };
    place(manager, path, binary, state_dir, manifest).map_err(after_stop)?;
    let (name, status) = start(manager, path, system).map_err(after_stop)?;
    let _ = writeln!(out, "registered the login service {name} ({}); it runs the server and restarts it", path.display());
    let _ = writeln!(out, "check it: {PROGRAM_NAME} daemon, or {status}");
    Ok(())
}

/// Records `manager`'s service file at `path` as a Service item, then writes it.
fn place(manager: ServiceManager, path: &Path, binary: &Path, state_dir: &Path, manifest: &mut InstallManifest) -> Result<(), String> {
    let text = match manager {
        ServiceManager::Launchd => launchd_plist(binary, state_dir),
        ServiceManager::Systemd => systemd_unit(binary, state_dir),
    };
    let digest = content_digest(&mut text.as_bytes()).map_err(|e| format!("cannot digest the text of {}: {e}", path.display()))?;
    create_dirs(path.parent().unwrap_or(path), manifest)?;
    let command = Some(binary.display().to_string());
    record_item(manifest, ManifestItem { command, digest: Some(digest), ..ManifestItem::new(ItemKind::Service, path) })?;
    std::fs::write(path, &text).map_err(|e| format!("cannot write {}: {e}", path.display()))
}

/// Loads and starts the service; returns its name and the command that shows its state.
fn start(manager: ServiceManager, path: &Path, system: &dyn InstallSystem) -> Result<(&'static str, String), String> {
    let fail = |why: String| format!("cannot start the login service: {why}");
    match manager {
        ServiceManager::Launchd => {
            let domain = launchd_domain(system)?;
            let target = format!("{domain}/{SERVICE_LABEL}");
            // Not loaded yet is the usual answer on a first install.
            let _ = system.run("launchctl", &["bootout", &target]);
            system.run("launchctl", &["enable", &target]).map_err(fail)?;
            system.run("launchctl", &["bootstrap", &domain, &path.display().to_string()]).map_err(fail)?;
            Ok((SERVICE_LABEL, format!("launchctl print {target}")))
        }
        ServiceManager::Systemd => {
            for args in [&["--user", "daemon-reload"][..], &["--user", "enable", SYSTEMD_UNIT], &["--user", "restart", SYSTEMD_UNIT]] {
                system.run("systemctl", args).map_err(fail)?;
            }
            Ok((SYSTEMD_UNIT, format!("systemctl --user status {PROGRAM_NAME}")))
        }
    }
}
