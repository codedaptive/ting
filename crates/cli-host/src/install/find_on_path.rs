use std::path::PathBuf;

pub(super) fn find_on_path(path_var: Option<&str>, name: &str) -> Option<PathBuf> {
    std::env::split_paths(path_var?)
        .filter(|dir| !dir.as_os_str().is_empty())
        .flat_map(|dir| {
            let exe = cfg!(windows).then(|| dir.join(format!("{name}.exe")));
            std::iter::once(dir.join(name)).chain(exe)
        })
        .find(|path| path.is_file())
}
