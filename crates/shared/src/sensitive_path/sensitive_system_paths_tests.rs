// codechi:test zit
//! The system set includes the filesystem's canonical root spellings.

use std::path::Path;

use super::fold_path_case::fold_path_case;
use super::native_real_path::native_real_path;
use super::sensitive_system_paths::sensitive_system_paths;

/// The entries this test checks, of the fork's SENSITIVE_PATHS (src/utils.ts:45-49).
#[cfg(unix)]
const NATIVE_ROOTS: [&str; 4] = ["/", "/etc", "/tmp", "/var"];
#[cfg(windows)]
const NATIVE_ROOTS: [&str; 3] = ["c:\\", "c:\\windows", "c:\\windows\\system32"];

#[test]
fn includes_resolvable_system_roots() {
    for path in NATIVE_ROOTS {
        if let Some(real) = native_real_path(Path::new(path)) {
            assert!(sensitive_system_paths().contains(&fold_path_case(&real.to_string_lossy())));
        }
    }
}
