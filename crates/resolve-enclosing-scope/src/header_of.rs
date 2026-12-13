//! `header_of`: a type declaration's header text.

use resolve_base_model::context::file_lines;
use resolve_base_model::context::ResolutionContext;
use shared_model::Node;

/// The lines a header may span: the declaration's first line and the 30 after it.
const HEADER_LINES: usize = 31;

/// `decl`'s text up to its body's `{`, each line read prefixed with a space, from its first line through at most the
/// 30 after it (the fork's `typeHeader`'s inner loop and `headerOf`, `name-matcher.ts:14435-14439`, `:14445-14454`).
/// `None` when its file cannot be read.
pub(crate) fn header_of(decl: &Node, ctx: &dyn ResolutionContext) -> Option<String> {
    let lines = file_lines(ctx, &decl.file_path)?;
    let first = usize::try_from(decl.start_line).ok()?.saturating_sub(1);
    let mut header = String::new();
    for line in lines.iter().skip(first).take(HEADER_LINES) {
        let brace = line.find('{');
        header.push(' ');
        header.push_str(brace.map_or(line.as_str(), |at| &line[..at]));
        if brace.is_some() {
            break;
        }
    }
    Some(header)
}
