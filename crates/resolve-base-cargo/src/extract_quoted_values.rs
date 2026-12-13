//! `extract_quoted_values`: the quoted strings of a TOML array's text.

/// The `"…"` and `'…'` strings of `list` (an array's text between its brackets), each trimmed, backslash escapes
/// taken literally, empty ones left out (the fork's `extractQuotedValues`).
pub(super) fn extract_quoted_values(list: &str) -> Vec<String> {
    let mut values = Vec::new();
    let mut quote: Option<char> = None;
    let mut escaped = false;
    let mut current = String::new();
    for ch in list.chars() {
        let Some(q) = quote else {
            if ch == '"' || ch == '\'' {
                quote = Some(ch);
                current.clear();
            }
            continue;
        };
        if escaped {
            current.push(ch);
            escaped = false;
        } else if ch == '\\' {
            escaped = true;
        } else if ch == q {
            values.push(current.trim().to_string());
            quote = None;
        } else {
            current.push(ch);
        }
    }
    values.retain(|v| !v.is_empty());
    values
}
