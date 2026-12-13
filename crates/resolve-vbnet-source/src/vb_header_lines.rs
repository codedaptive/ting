//! `vb_header_lines`: a VB.NET file's lines before its first declaration.

use std::sync::LazyLock;

use resolve_base_model::context::ResolutionContext;
use regex::Regex;

use crate::vb_code::vb_code_lines;

/// A line opening a declaration. `(?:[^0-9A-Za-z_]|$)` is the fork's ASCII `\b` after the keyword.
static DECLARATION: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(
        r"(?i)^\s*(?:Namespace|Module|Class|Structure|Interface|Enum|Delegate|Public|Friend|Private|Protected|Partial|NotInheritable|MustInherit)(?:[^0-9A-Za-z_]|$)",
    )
    .ok()
});

/// `file`'s code lines (see `vb_code_lines`) before its first declaration line, where its `Option` and `Imports`
/// statements are; all of them when it has none (fork `headerLines`, vbnet-receivers.ts:682-688).
pub fn vb_header_lines(file: &str, ctx: &dyn ResolutionContext) -> Vec<String> {
    let mut lines = vb_code_lines(file, ctx);
    let Some(head) = DECLARATION.as_ref() else {
        return lines;
    };
    if let Some(end) = lines.iter().position(|line| head.is_match(line)) {
        lines.truncate(end);
    }
    lines
}
