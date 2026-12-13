//! `has_mpeg_ts_extension`: the one extension MPEG-TS shares with a language.

/// Whether `file_path` ends in `.ts`, any case, with at least one character before it (the fork's
/// `filePath.length > 3 && filePath.slice(-3).toLowerCase() === '.ts'`).
pub fn has_mpeg_ts_extension(file_path: &str) -> bool {
    let bytes = file_path.as_bytes();
    bytes.len() > 3 && bytes[bytes.len() - 3..].eq_ignore_ascii_case(b".ts")
}
