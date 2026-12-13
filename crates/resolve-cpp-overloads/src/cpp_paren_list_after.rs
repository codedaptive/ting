//! `cpp_paren_list_after`: the parenthesized list after a name at a place in a file, read as C++ text.

use crate::cpp_paren_list_in::cpp_paren_list_in;
use ::resolve_base::context::ResolutionContext;

/// How many lines from the name's line on its list is looked for in (fork `cppParenListAfter`'s `line + 11`).
const LINES_READ: usize = 12;

/// The balanced `( … )` after `name` from line `line` (1-based) and byte `column` of the file `file` on, read over
/// that line and the eleven after it, without its parentheses; `None` when the file cannot be read or no list follows
/// the name there (fork `cppParenListAfter`, name-matcher.ts:33130-33134). The name match's overload retarget reads
/// Kotlin and Scala argument and parameter lists through it too, as the fork does.
pub fn cpp_paren_list_after(
    file: &str,
    line: u32,
    column: usize,
    name: &str,
    ctx: &dyn ResolutionContext,
) -> Option<String> {
    let lines = ctx.read_lines(file)?;
    let first = (line as usize).saturating_sub(1).min(lines.len());
    let last = (first + LINES_READ).min(lines.len());
    cpp_paren_list_in(&lines[first..last].join("\n"), column, name)
}
