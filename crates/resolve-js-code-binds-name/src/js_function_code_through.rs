//! The function's lines from its first through a given line, comments blanked (4fdda779 name-matcher.ts:13948-13975).

use std::sync::Arc;

use shared_model::Node;

use crate::stripped_function::stripped_function;

/// Lines `func.start_line` through `line` of `all` (`file_path`'s lines; or through the function's last, when it ends
/// sooner), joined with `\n` and comments blanked; empty when `line` is before the function. Stripping keeps every
/// line's length in bytes, so the whole function is stripped and cut at that line's end, as the fork cuts it.
///
/// The stripped function comes from `stripped_function`, which remembers it per thread for the very `all` passed in.
pub(crate) fn js_function_code_through(func: &Node, all: &Arc<[String]>, file_path: &str, line: u32) -> String {
    let index = |n: u32| usize::try_from(n).unwrap_or(usize::MAX);
    let start = index(func.start_line);
    let line = index(line);
    // The fork's `min(line, startLine - 1 + lines) - startLine` is negative, giving nothing, exactly when `line` is
    // before the function or the function has no lines.
    if line < start {
        return String::new();
    }
    let function = stripped_function(func, all, file_path);
    let last = (line - start).min(function.line_ends.len().saturating_sub(1));
    function.line_ends.get(last).map_or_else(String::new, |&end| function.code[..end].to_string())
}
