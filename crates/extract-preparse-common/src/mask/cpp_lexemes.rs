//! `cpp_lexemes`: the matches of the fork's `CPP_COMMENT_OR_LITERAL_RE` (`languages/c-cpp.ts`).

use ::source_files::cpp::literal_end;

/// The comments and the string and character literals of `view`, in order, as `(start, end, is_comment)`: the
/// matches of the fork's global regex
/// `\/\/(?:\\\r?\n|[^\r\n])*|\/\*[\s\S]*?(?:\*\/|$)|"…"|(?<!\w)(?:u8|[LuU])?'…'` (`literal_end` for the last two).
/// A `//` comment runs to its line end, a `\` before the newline continuing it; a `/*` comment to its `*/` or the
/// end of the text. Raw strings are no lexeme here: the passes mask them first (`RawStrings::mask`).
pub(crate) fn cpp_lexemes(view: &[u8]) -> Vec<(usize, usize, bool)> {
    let mut out = Vec::new();
    let mut at = 0;
    while at < view.len() {
        if view[at..].starts_with(b"//") {
            let mut i = at + 2;
            while i < view.len() {
                if view[i] == b'\\' && view[i + 1..].starts_with(b"\r\n") {
                    i += 3;
                } else if view[i] == b'\\' && view.get(i + 1) == Some(&b'\n') {
                    i += 2;
                } else if view[i] == b'\r' || view[i] == b'\n' {
                    break;
                } else {
                    i += 1;
                }
            }
            out.push((at, i, true));
            at = i;
        } else if view[at..].starts_with(b"/*") {
            let end = view[at + 2..].windows(2).position(|w| w == b"*/").map_or(view.len(), |k| at + 2 + k + 2);
            out.push((at, end, true));
            at = end;
        } else if let Some(end) = literal_end(view, at) {
            out.push((at, end, false));
            at = end;
        } else {
            at += 1;
        }
    }
    out
}
