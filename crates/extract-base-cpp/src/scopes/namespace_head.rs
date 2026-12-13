//! `namespace_head`: the brace scanner's `namespaceHead`.

use super::{scope_paren_end, scope_word_end, skip_scope_blank};
use ::source_files::js::index_of;

/// After the `namespace` keyword ending at `from`: the name as written (`a::inline b`; empty for an anonymous
/// namespace) and the offset of the `{` that opens the body. None for anything else, such as `using namespace std;`
/// or `namespace fs = std::filesystem;`. Takes C++17 attributes (`namespace [[deprecated]] old {`), nested and
/// inline names, and attribute macros after the name (`namespace std _GLIBCXX_VISIBILITY(default) {`).
pub(crate) fn namespace_head(units: &[u16], view: &[u8], from: usize) -> Option<(String, usize)> {
    let mut i = skip_scope_blank(view, from);
    while view[i..].starts_with(b"[[") {
        let end = index_of(view, b"]]", i + 2)?;
        i = skip_scope_blank(view, end + 2);
    }
    let mut name: Option<(usize, usize)> = None;
    while let Some(end) = scope_word_end(view, i) {
        name = Some((name.map_or(i, |n| n.0), end));
        i = skip_scope_blank(view, end);
        if !view[i..].starts_with(b"::") {
            break;
        }
        i = skip_scope_blank(view, i + 2);
        if let Some(inline) = scope_word_end(view, i) {
            if &view[i..inline] == b"inline" {
                i = skip_scope_blank(view, inline);
            }
        }
    }
    // Attribute macros after a name, each with its `(…)`.
    while name.is_some() {
        let Some(end) = scope_word_end(view, i) else { break };
        let paren = skip_scope_blank(view, end);
        let after = if view.get(paren) == Some(&b'(') {
            scope_paren_end(view, paren)
        } else {
            None
        };
        i = skip_scope_blank(view, after?);
    }
    if view.get(i) != Some(&b'{') {
        return None;
    }
    Some((
        name.map_or_else(String::new, |(s, e)| String::from_utf16_lossy(&units[s..e])),
        i,
    ))
}
