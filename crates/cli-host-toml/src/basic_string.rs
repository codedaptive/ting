//! `basic_string`: a value as a TOML basic string.

/// `value` as a TOML basic string, quotes included: `\` and `"` backslash-escaped, control characters as `\uXXXX`.
/// What `string_line` writes each value as and `add_toml_http_entry` each header name and variable name as.
pub(super) fn basic_string(value: &str) -> String {
    let mut quoted = String::from('"');
    for c in value.chars() {
        match c {
            '\\' => quoted.push_str("\\\\"),
            '"' => quoted.push_str("\\\""),
            c if c.is_control() => quoted.push_str(&format!("\\u{:04X}", c as u32)),
            c => quoted.push(c),
        }
    }
    quoted.push('"');
    quoted
}
