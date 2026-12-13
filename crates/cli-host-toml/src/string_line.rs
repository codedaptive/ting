//! `string_line`: a `key = "value"` line of the entry, written by add and matched by remove.

use super::basic_string::basic_string;

/// `<key> = "<value>"` with the value as a TOML basic string; `key` is written as given.
pub(crate) fn string_line(key: &str, value: &str) -> String {
    format!("{key} = {}", basic_string(value))
}
