//! `parent_dir`: the directory of a project-relative path.

/// The directory holding `file`, empty at the project root (fork `parentDir`, `dart-libraries.ts:402-405`).
pub fn parent_dir(file: &str) -> &str {
    file.rfind('/').map_or("", |cut| &file[..cut])
}
