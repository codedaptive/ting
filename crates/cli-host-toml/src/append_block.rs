//! `append_block`: the entry's block added at the end of `config.toml` text.

use super::header::HEADER;

/// `text` with the entry's block added at the end: a non-empty text first gets a final newline if it lacks one, then
/// one blank line, then `HEADER` and `lines`, each ending in a newline; an empty text gets the block alone. Both
/// forms of the entry (`add_toml_mcp_entry`'s and `add_toml_http_entry`'s) are written through it.
pub(super) fn append_block(text: &str, lines: &[&str]) -> String {
    let mut out = text.to_owned();
    if !out.is_empty() {
        if !out.ends_with('\n') {
            out.push('\n');
        }
        out.push('\n');
    }
    for line in std::iter::once(HEADER).chain(lines.iter().copied()) {
        out.push_str(line);
        out.push('\n');
    }
    out
}
