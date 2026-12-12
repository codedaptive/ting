use std::path::PathBuf;

pub(super) fn find_on_path(path_var: Option<&str>, name: &str) -> Option<PathBuf> {
    std::env::split_paths(path_var?)
        .filter(|dir| !dir.as_os_str().is_empty())
        .map(|dir| dir.join(name))
        .find(|path| path.is_file())
}
