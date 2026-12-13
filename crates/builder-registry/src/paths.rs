use sha2::{Digest, Sha256};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::{fs, io};

/// `<state dir>/projects`: machine-wide, shared by the server and every CLI command of one state dir.
pub fn registry_dir(state_dir: &Path) -> PathBuf {
    state_dir.join("projects")
}

/// `<registry dir>/<first 16 hex digits of sha256(canonical_root)>.json`: named by a hash of the canonical root, so
/// every spelling of a directory lands on one record, and the same name the fork gives it.
pub fn record_path(state_dir: &Path, canonical_root: &str) -> PathBuf {
    let digest = Sha256::digest(canonical_root.as_bytes());
    let hash: String = digest[..8].iter().map(|b| format!("{b:02x}")).collect();
    registry_dir(state_dir).join(format!("{hash}.json"))
}

/// `<state dir>/project-layers/<the file name of the root's record>`. Outside `projects/`, so neither
/// `list_registered_projects` (which reads every `.json` there) nor the fork reads a layer record as a project
/// record.
pub fn layer_path(state_dir: &Path, canonical_root: &str) -> PathBuf {
    let record = record_path(state_dir, canonical_root);
    let mut path = state_dir.join("project-layers");
    path.extend(record.file_name());
    path
}

/// Creates `dir` and any missing parents; a folder already there is fine. On unix each folder it creates gets mode
/// 0700.
#[cfg(unix)]
pub(crate) fn create_private_dir(dir: &Path) -> io::Result<()> {
    use std::os::unix::fs::DirBuilderExt;
    std::fs::DirBuilder::new().recursive(true).mode(0o700).create(dir)
}

/// Creates `dir` and any missing parents; a folder already there is fine. Windows has no mode bits (the fork's Node
/// `mkdir` mode is ignored there too), so the folders get default permissions and the state folder's own access
/// list applies.
#[cfg(not(unix))]
pub(crate) fn create_private_dir(dir: &Path) -> io::Result<()> {
    std::fs::DirBuilder::new().recursive(true).create(dir)
}

/// An `InvalidInput` error carrying `message`.
pub(crate) fn invalid_input(message: String) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message)
}

/// The fork's `isAbsent`: lstat says NotFound or NotADirectory. Any other lstat error proves nothing is missing, and
/// a dangling symlink is an entry, so it is not absent.
pub(crate) fn is_absent(path: &Path) -> bool {
    fs::symlink_metadata(path).is_err_and(|err| matches!(err.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory))
}
