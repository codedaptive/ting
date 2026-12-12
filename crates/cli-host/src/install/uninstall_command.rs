use super::{
    harness::Harness, remove_grok_mcp::remove_grok_mcp,
    install_env::InstallEnv, install_manifest::InstallManifest, item_kind::ItemKind, load_manifest::load_manifest,
    manifest_item::ManifestItem, parse_uninstall_args::parse_uninstall_args, remove_item::remove_item,
    save_manifest::save_manifest, service::{remove_service, ServiceManager},
};
use std::io::Write;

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
    let path = ::server_host::daemon::default_state_dir(env.xdg_state_home.as_deref(), &env.home).join("install.json");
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
            (ItemKind::Service, Some(manager)) => remove_service(manager, item, env.system.as_ref(), out),
            (ItemKind::Service, None) => Err(format!("cannot remove the login service {}: this OS has no service manager", item.path.display())),
            (ItemKind::Mcp, _) if item.harness == Some(Harness::Grok) => {
                remove_grok_mcp(item, env.system.as_ref(), env.path.as_deref(), out)
            }
            _ => remove_item(item, out),
        };
        if let Err(message) = removed {
            let _ = writeln!(err, "error: {message}");
            failed.push(item.clone());
        }
    }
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
