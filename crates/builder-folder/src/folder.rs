use host_lock::writer::writer_pid_path;
use std::path::{Path, PathBuf};
use store::location::index_dir_in;

/// The data-folder name `folder` gives at `root`, or None when it is the default folder's: `folder` absent or blank,
/// or resolving (store's `index_dir_in`, which maps an invalid name to the default) to the same directory name
/// as the default folder (`index_folder(None)`). So a request naming the default folder's own name and one naming
/// no folder key one hold of one index, never two handles on one database.
pub fn folder_key(root: &Path, folder: Option<&str>) -> Option<String> {
    let name = named_folder(folder)?;
    let resolved = index_dir_in(root, Some(name));
    let default = index_dir_in(root, index_folder(None).as_deref());
    let resolved = resolved.file_name()?;
    (Some(resolved) != default.file_name()).then(|| resolved.to_string_lossy().into_owned())
}

/// The request's folder (`named_folder`), else this process's `CCTING_DIR` (a value that is not valid UTF-8
/// counts as unset), as store's forms without `_in` read it, so the default folder resolves exactly as they do. The
/// one place builder reads `CCTING_DIR`.
pub fn index_folder(folder: Option<&str>) -> Option<String> {
    named_folder(folder).map(str::to_owned).or_else(|| std::env::var("CCTING_DIR").ok())
}

/// `folder` trimmed; None when it is absent or blank, which means the default folder.
pub(crate) fn named_folder(folder: Option<&str>) -> Option<&str> {
    folder.map(str::trim).filter(|name| !name.is_empty())
}

/// `lock_file` (`writer.pid` or `rebuild.pid`) of `root` in `folder`: for a named folder (`named_folder`), in that
/// folder of the canonical root (an unresolved root kept as written, as `writer_pid_path` does); for the default
/// folder, host_lock's `writer_pid_path`.
pub fn lock_path_in(root: &Path, folder: Option<&str>, lock_file: &str) -> PathBuf {
    let Some(name) = named_folder(folder) else {
        return writer_pid_path(root, lock_file);
    };
    let root = std::fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
    index_dir_in(&root, Some(name)).join(lock_file)
}
