//! `go_header_blocks`: the blocks an `if` / `for` / `switch` header's names live in.

use resolve_go_declarations::go_window;
use resolve_go_packages::is_go_ident_byte;
use crate::go_scope_index::GoScopeIndex;

/// The blocks of the statement whose header declares at `at`, as `(open, close)` (fork `goHeaderBlocks`,
/// `src/resolution/name-matcher.ts:3662-3681`). gofmt ends a header's line with its block's `{`, so a `{` with more
/// on its line (a composite literal's in the header) is skipped whole; an `else` after a block chains the next one.
pub(crate) fn go_header_blocks(index: &GoScopeIndex, at: usize) -> Vec<(usize, usize)> {
    let code = index.code.as_str();
    let bytes = code.as_bytes();
    let mut blocks = Vec::new();
    let mut depth = 0i64;
    let mut i = at;
    while i < bytes.len() {
        match bytes[i] {
            b'(' | b'[' => depth += 1,
            b')' | b']' => depth -= 1,
            b'}' => break,
            b'{' => {
                let end = index.close.get(&i).copied().unwrap_or(code.len());
                if depth != 0 || !ends_line(go_window(code, i + 1, i + 80)) {
                    i = end + 1;
                    continue;
                }
                blocks.push((i, end));
                let Some(chained) = else_len(go_window(code, end + 1, end + 40)) else { break };
                i = end + chained;
                depth = 0;
            }
            _ => {}
        }
        i += 1;
    }
    blocks
}

/// Whether only blanks stand before the line's end (or the window's): `^[ \t]*(?:\n|$)`.
fn ends_line(window: &str) -> bool {
    let rest = window.trim_start_matches([' ', '\t']);
    rest.is_empty() || rest.starts_with('\n')
}

/// The length of a leading `else` with its blanks around: `^[ \t]*else\b[ \t]*`.
fn else_len(window: &str) -> Option<usize> {
    let rest = window.trim_start_matches([' ', '\t']).strip_prefix("else")?;
    if rest.as_bytes().first().is_some_and(|&c| is_go_ident_byte(c)) {
        return None;
    }
    Some(window.len() - rest.trim_start_matches([' ', '\t']).len())
}
