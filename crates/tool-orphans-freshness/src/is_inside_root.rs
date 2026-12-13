//! `is_inside_root`: whether a diff path may be joined onto the project root.

/// The fork's `isInsideRoot`: a non-empty relative path with no NUL and no `..` segment, split on `/` or `\`. An
/// absolute path is one starting with `/` (or, on Windows, `\` or a drive prefix), as Node's `path.isAbsolute` reads
/// it on each platform.
pub fn is_inside_root(rel: &str) -> bool {
    if rel.is_empty() || rel.contains('\0') || is_absolute(rel) {
        return false;
    }
    rel.split(['/', '\\']).all(|segment| segment != "..")
}

/// Node's `path.isAbsolute` on this platform.
fn is_absolute(rel: &str) -> bool {
    if cfg!(windows) {
        let bytes = rel.as_bytes();
        let drive = bytes.len() >= 3 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':';
        rel.starts_with(['/', '\\']) || (drive && matches!(bytes[2], b'/' | b'\\'))
    } else {
        rel.starts_with('/')
    }
}
