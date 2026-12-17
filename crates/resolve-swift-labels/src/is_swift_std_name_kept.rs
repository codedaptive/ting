//! `is_swift_std_name_kept`: is a standard-library method name on an untyped Swift receiver the project's own?

use resolve_receiver_words::owner_name;
use shared_text::is_js_whitespace as is_js_space;
use resolve_swift_call_shape::swift_decl_of;
use crate::call_site_text;
use crate::swift_call_fits_labels;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Language;
use shared_model::Node;

/// Whether a Swift member `n` whose name is a standard-library method's is kept for a call on a receiver that does not
/// name its owner (fork `isSwiftStdNameKept`, name-matcher.ts:7613-7623): `n`'s owner is an outside type the project
/// only extends (`extension Array { func sorted(limit:) }`, `swift_decl_of` finds no project type of that name), the
/// first `.name` access from the call's position is followed by `(` (a trailing-closure call does not take a later
/// call's labels), and the call's argument labels fit `n`'s parameters (`swift_call_fits_labels`). `xs.sorted()` on an
/// `[Int]` is the standard library's, and arguments that cannot be read keep nothing.
pub(crate) fn is_swift_std_name_kept(n: &Node, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> bool {
    if n.language != Language::Swift {
        return false;
    }
    let Some(owner) = owner_name(n) else {
        return false;
    };
    if swift_decl_of(owner, ctx).1 {
        return false;
    }
    let Some(text) = call_site_text(&r.file_path, r.line, r.column, ctx) else {
        return false;
    };
    access_opens_call(&text, &n.name) && swift_call_fits_labels(r, n, ctx) == Some(true)
}

/// Whether the first `.` + optional whitespace + `name` in `text` that no word character or `$` follows is itself
/// followed by optional whitespace and `(` (fork `\.\s*NAME(?![\w$])` then `^\s*\(`, scanned rather than compiled
/// from the name). Whitespace is JS `\s` (`is_js_space`): U+FEFF counts, U+0085 does not.
fn access_opens_call(text: &str, name: &str) -> bool {
    for (dot, _) in text.match_indices('.') {
        let after = text[dot + 1..].trim_start_matches(is_js_space);
        let Some(rest) = after.strip_prefix(name) else {
            continue;
        };
        if rest.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_' || c == '$') {
            continue;
        }
        return rest.trim_start_matches(is_js_space).starts_with('(');
    }
    false
}
