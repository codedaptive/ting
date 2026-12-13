//! `write_hook`: write a hook file and, on unix, make it executable.

use std::path::Path;

/// Writes `content` to `file`. On unix it then sets the file `0755` so git can run it; a failure to set the mode is
/// ignored, since the hook is already written. On other targets (Windows) it only writes: there is no mode bit, and
/// git for Windows runs a hook by its shebang.
#[cfg(unix)]
pub(super) fn write_hook(file: &Path, content: &str) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    std::fs::write(file, content)?;
    let _ = std::fs::set_permissions(file, std::fs::Permissions::from_mode(0o755));
    Ok(())
}

/// Writes `content` to `file`; see the unix form above for why no mode is set here.
#[cfg(not(unix))]
pub(super) fn write_hook(file: &Path, content: &str) -> std::io::Result<()> {
    std::fs::write(file, content)
}
