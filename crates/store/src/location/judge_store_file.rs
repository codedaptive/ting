use std::io::ErrorKind;
use std::path::Path;

use super::sidecar_path::sidecar_path;
use super::{judge_store_file_content, StoreFileVerdict, REBUILD_FOLDER};

pub fn judge_store_file(path: &Path) -> StoreFileVerdict {
    let metadata = match std::fs::symlink_metadata(path) {
        Ok(metadata) if metadata.is_symlink() => return StoreFileVerdict::Missing,
        Ok(metadata) => metadata,
        Err(error) if error.kind() == ErrorKind::NotFound => return StoreFileVerdict::Missing,
        Err(_) => return StoreFileVerdict::Unknown,
    };
    if !metadata.is_file() || has_pending_side(path) {
        return StoreFileVerdict::Foreign;
    }
    let in_rebuild = path.parent().and_then(Path::file_name).is_some_and(|name| name == REBUILD_FOLDER);
    if in_rebuild && metadata.len() > 0 {
        return StoreFileVerdict::Foreign;
    }
    judge_store_file_content(path)
}

fn has_pending_side(path: &Path) -> bool {
    ["-journal", "-wal"].iter().any(|side| match std::fs::symlink_metadata(sidecar_path(path, side)) {
        Ok(metadata) => !metadata.is_file() || metadata.len() > 0,
        Err(error) => error.kind() != ErrorKind::NotFound,
    })
}
