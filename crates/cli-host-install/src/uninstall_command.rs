//! `<program> uninstall`: remove what `<program> install` placed, as its manifest records it.

use cli_host_harness::{InstallEnv, parse_uninstall_args};
use cli_host_manifest::{InstallManifest, ItemKind, load_manifest, ManifestItem, save_manifest};
use cli_host_files::remove_item;
use cli_host_service::{remove_service, ServiceManager};
use std::io::Write;

/// Removes the manifest's items in the order login service, MCP entries, skills, links, binary, then the
/// directories install created (deepest first, once empty). The login service is stopped and unloaded before its
/// file goes (`remove_service`), so no server it ran is left behind; on an OS without a login service manager it
/// cannot be, and stays recorded with an error. Each other item goes only while it is still what install placed;
/// otherwise it is left, said on `out`, and dropped from the record, since it is not install's. An item whose removal
/// failed stays recorded, with the recorded directories that still exist: the manifest is written back with those, so
/// a later uninstall retries them, and is deleted only when none remain. Without a manifest it says there is nothing
/// to uninstall and touches nothing. The manifest is read from `install.json` in `default_state_dir`, which
/// `CCTING_STATE_DIR` does not move. It never asks, so `-y` changes nothing. Returns 1 for an argument error, an
/// unreadable manifest, or when a removal failed (each `error: ` on `err`; the rest still run); else 0.
pub fn uninstall_command(
    args: &[String],
    env: &InstallEnv,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let program = shared::PROGRAM_NAME;
    let opts = match parse_uninstall_args(args) {
        Ok(opts) => opts,
        Err(message) => {
            let _ = writeln!(err, "error: {message}");
            return 1;
        }
    };
    if opts.help {
        let _ = write!(
            out,
            "Usage: {program} uninstall [options]\n\n\
             Removes what `{program} install` placed and still finds as it placed it.\n\n\
             Options:\n\
             \x20 -y, --yes    accepted; uninstall never asks\n\
             \x20 -h, --help   show this help\n"
        );
        return 0;
    }
    let path = ::ccsrv_daemon::default_state_dir(&::server_host_proxy::daemon::TING, env.xdg_state_home.as_deref(), &env.home).join("install.json");
    let manifest = match load_manifest(&path) {
        Ok(Some(manifest)) => manifest,
        Ok(None) => {
            let _ = writeln!(out, "Nothing to uninstall: no install manifest at {}", path.display());
            return 0;
        }
        Err(message) => {
            let _ = writeln!(err, "error: {message}");
            return 1;
        }
    };
    let mut failed = Vec::new();
    for item in removal_order(&manifest.items) {
        let removed = match (item.kind, ServiceManager::for_os(env.os)) {
            (ItemKind::Mcp, _) if item.is_grok_mcp() => {
                env.system.run("grok", &["mcp", "remove", cli_host_json::NAME]).map(|_| {
                    let _ = writeln!(out, "removed the ccting entry from Grok Build");
                    true
                })
            }
            (ItemKind::Service, Some(manager)) => remove_service(manager, item, env.system.as_ref(), out),
            (ItemKind::Service, None) => Err(format!("cannot remove the login service {}: this OS has no service manager", item.path.display())),
            _ => remove_item(item, out),
        };
        if let Err(message) = removed {
            let _ = writeln!(err, "error: {message}");
            failed.push(item.clone());
        }
    }
    // The failed items' directories are still in use, so they stay recorded for the uninstall that retries them.
    if !failed.is_empty() {
        let dirs: Vec<ManifestItem> = manifest.items.iter()
            .filter(|item| item.kind == ItemKind::Dir && item.path.exists() && !failed.contains(item))
            .cloned().collect();
        failed.extend(dirs);
    }
    let kept = InstallManifest { path: manifest.path, items: failed };
    if let Err(message) = finish(&kept, out) {
        let _ = writeln!(err, "error: {message}");
        return 1;
    }
    i32::from(!kept.items.is_empty())
}

/// Writes back the manifest of the items still recorded, or deletes it when there are none.
fn finish(kept: &InstallManifest, out: &mut dyn Write) -> Result<(), String> {
    let path = &kept.path;
    if kept.items.is_empty() {
        std::fs::remove_file(path).map_err(|e| format!("cannot remove {}: {e}", path.display()))?;
        let _ = writeln!(out, "removed {}", path.display());
    } else {
        save_manifest(kept)?;
        let _ = writeln!(out, "kept {} with the {} items not removed", path.display(), kept.items.len());
    }
    Ok(())
}

/// The login service, MCP entries, skills, links, the binary, then directories with the deepest first, so each is
/// empty when reached. The service goes first so the server it runs stops before the entries that reach it go.
fn removal_order(items: &[ManifestItem]) -> Vec<&ManifestItem> {
    let mut ordered: Vec<&ManifestItem> = Vec::new();
    for kind in [ItemKind::Service, ItemKind::Mcp, ItemKind::Skill, ItemKind::Link, ItemKind::Binary] {
        ordered.extend(items.iter().filter(|item| item.kind == kind));
    }
    let mut dirs: Vec<&ManifestItem> = items.iter().filter(|item| item.kind == ItemKind::Dir).collect();
    dirs.sort_by_key(|item| std::cmp::Reverse(item.path.components().count()));
    ordered.extend(dirs);
    ordered
}
