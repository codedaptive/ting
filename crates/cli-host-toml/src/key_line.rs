//! `key_line`: the dotted key and value text of a TOML key/value line.

use super::key_path::key_path;

/// The keys of `line` when it is a key/value line, and the value text after `=`, trimmed. None for any other line:
/// blank, a comment, a table header, or a continuation line of a multi-line value that does not start `<key> =`.
pub(crate) fn key_line(line: &str) -> Option<(Vec<String>, &str)> {
    let (keys, rest) = key_path(line)?;
    Some((keys, rest.strip_prefix('=')?.trim()))
}
