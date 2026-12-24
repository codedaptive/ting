use std::path::Path;

pub(super) fn read_install_key_bytes(key_file: &Path) -> Option<[u8; 32]> {
    let metadata = std::fs::symlink_metadata(key_file).ok()?;
    if !metadata.is_file() || metadata.len() != 32 {
        return None;
    }
    std::fs::read(key_file).ok()?.try_into().ok()
}
