//! `go_dir_of`: a Go path's directory, with the project root as `""`.

use crate::go_package_dir::go_package_dir;

/// The directory of `path` as the module walk keys it: `""` for the project root, else `go_package_dir` (fork
/// `src/resolution/index.ts:4850-4853`, `goDirOf`).
pub(crate) fn go_dir_of(path: &str) -> String {
    let dir = go_package_dir(path);
    if dir == "." || dir == "/" {
        String::new()
    } else {
        dir
    }
}
