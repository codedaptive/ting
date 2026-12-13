//! `go_package_dir`: the directory of a Go file, which is its package.

/// The `/`-separated directory of `file_path` (backslashes read as `/`), `.` for a file at the project root: Go keeps
/// one package per directory (fork `src/resolution/name-matcher.ts:25847-25849`, `goPackageDir`, a posix dirname).
pub fn go_package_dir(file_path: &str) -> String {
    let path = file_path.replace('\\', "/");
    match path.rfind('/') {
        None => ".".to_string(),
        Some(0) => "/".to_string(),
        Some(slash) => path[..slash].to_string(),
    }
}
