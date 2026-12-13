//! `package_manager_prefix`: the package manager prefix a binary resolves under, if any.

use std::path::{Path, PathBuf};

/// Homebrew's prefixes on Apple silicon, on Intel, and its default Linux prefix. A binary a package manager placed is
/// used where it is (SPEC-install item 3).
const PREFIXES: [&str; 3] = ["/opt/homebrew", "/usr/local", "/home/linuxbrew/.linuxbrew"];

/// The prefix `exe` is under, comparing resolved paths (`exe` and each prefix with symlinks followed, the raw path when
/// one does not resolve) by whole path components, so a symlinked prefix matches and `/usr/localx` is not under
/// `/usr/local` (SPEC-install item 3).
pub fn package_manager_prefix(exe: &Path) -> Option<&'static str> {
    let exe = resolved(exe);
    PREFIXES.into_iter().find(|prefix| exe.starts_with(resolved(Path::new(prefix))))
}

fn resolved(path: &Path) -> PathBuf {
    std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
}
