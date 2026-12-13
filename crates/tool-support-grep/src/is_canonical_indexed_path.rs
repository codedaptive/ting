/// Port of grep-core.ts `isCanonicalIndexedPath` on POSIX, including win32 absolute-path refusal.
/// The fork's win32-specific branch is not implemented.
pub fn is_canonical_indexed_path(path: &str) -> bool {
    let bytes = path.as_bytes();
    let drive_absolute =
        bytes.len() >= 3 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' && matches!(bytes[2], b'/' | b'\\');
    !path.is_empty()
        && !path.contains('\0')
        && !path.starts_with(['/', '\\'])
        && !drive_absolute
        && path.split('/').all(|part| !matches!(part, "" | "." | ".."))
}
