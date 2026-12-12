use super::{
    file_has_digest::file_has_digest, is_link_to::is_link_to, item_kind::ItemKind, manifest_item::ManifestItem,
    harness::Harness, install_system::InstallSystem, remove_grok_mcp::remove_grok_mcp, remove_mcp_entry::remove_mcp_entry,
};
use std::io::{ErrorKind, Write};

pub(super) fn remove_item(item: &ManifestItem, system: &dyn InstallSystem, path_var: Option<&str>, out: &mut dyn Write) -> Result<bool, String> {
    if item.kind == ItemKind::Mcp && item.harness == Some(Harness::Grok) {
        return remove_grok_mcp(item, system, path_var, out);
    }
    remove_file_item(item, out)
}

fn remove_file_item(item: &ManifestItem, out: &mut dyn Write) -> Result<bool, String> {
    let path = &item.path;
    let fail = |e: std::io::Error| format!("cannot remove {}: {e}", path.display());
    let meta = match std::fs::symlink_metadata(path) {
        Ok(meta) => meta,
        Err(e) if e.kind() == ErrorKind::NotFound => {
            let _ = writeln!(out, "skipped {}: it is gone", path.display());
            return Ok(true);
        }
        Err(e) => return Err(fail(e)),
    };
    let ours = match item.kind {
        ItemKind::Mcp => return remove_mcp_entry(item, out).map(|()| std::fs::symlink_metadata(path).is_err()),
        ItemKind::Skill | ItemKind::Binary | ItemKind::Service => file_has_digest(path, item.digest.as_deref())?,
        ItemKind::Link => is_link_to(path, item.target.as_deref()),
        ItemKind::Dir => meta.is_dir(),
    };
    if !ours {
        let _ = writeln!(out, "skipped {}: changed since install", path.display());
        return Ok(false);
    }
    if item.kind == ItemKind::Dir {
        if std::fs::read_dir(path).map_err(fail)?.next().is_some() {
            let _ = writeln!(out, "left {}: not empty", path.display());
            return Ok(false);
        }
        std::fs::remove_dir(path).map_err(fail)?;
    } else {
        std::fs::remove_file(path).map_err(fail)?;
    }
    let _ = writeln!(out, "removed {}", path.display());
    Ok(true)
}
