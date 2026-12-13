//! `table_header`: the key path of a TOML table header line.

use super::key_path::key_path;

/// The keys of `line` when it is a table header `[ ... ]`, whitespace around the brackets ignored and a trailing
/// `# comment` dropped. None for any other line, an array-of-tables header `[[ ... ]]` included.
pub(crate) fn table_header(line: &str) -> Option<Vec<String>> {
    let inner = line.trim_start().strip_prefix('[')?;
    if inner.starts_with('[') {
        return None;
    }
    let (keys, rest) = key_path(inner)?;
    let after = rest.strip_prefix(']')?.trim();
    (after.is_empty() || after.starts_with('#')).then_some(keys)
}
