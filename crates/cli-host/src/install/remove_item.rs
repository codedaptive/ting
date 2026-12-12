//! `remove_item`: remove one placed item if it is still what install placed.

use super::{
    file_has_digest::file_has_digest, is_link_to::is_link_to, item_kind::ItemKind, manifest_item::ManifestItem,
    remove_mcp_entry::remove_mcp_entry,
};
use std::io::{ErrorKind, Write};

/// An MCP entry goes through `remove_mcp_entry`; a skill, binary or login service file is removed while it is a
/// regular file with the recorded digest (no digest recorded counts as changed); a link while it still points at its recorded target; a
/// directory once it is empty. Anything else is left and said on `out`. Returns true when the path is now absent
/// (removed, or already gone; for an MCP entry, once its config file is gone), false when it is still there (changed
/// since install, a directory not empty, or a config file kept after its entry was taken out). Only a path that does
/// not exist is gone; any other failure to look at or read it is an error, so the caller keeps the item recorded.
pub(super) fn remove_item(item: &ManifestItem, out: &mut dyn Write) -> Result<bool, String> {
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
