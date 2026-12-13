//! `cpp_member_operator`: the operator a C++ member call is written with.

use resolve_base_model::context::{file_lines, ResolutionContext};
use resolve_base_model::types::UnresolvedRef;

/// How many lines past the call's own a member operator is looked for, when the receiver ends its line
/// (`symbols_by_parent_` on one line, `.insert(…)` on the next).
const NEXT_LINES: usize = 3;

/// The operator the C++ member call at `r` is written with: `Some(".")` for `receiver.method(…)`, `Some("->")`
/// through a pointer, iterator or smart pointer, `None` when the source does not show it. Line `r.line` must hold
/// `receiver` at byte column `r.column`; the operator is read after it, or at the start of one of the next three
/// lines while what comes before is blank (fork `cppMemberOperator`, name-matcher.ts:18145-18153).
pub(crate) fn cpp_member_operator(
    receiver: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Option<&'static str> {
    let lines = file_lines(ctx, &r.file_path)?;
    let line = r.line as usize;
    let at = lines.get(line.checked_sub(1)?)?.get(r.column as usize..)?;
    let mut rest = at.strip_prefix(receiver)?;
    let last = lines.len().min(line + NEXT_LINES);
    let mut next = line;
    while rest.trim().is_empty() && next < last {
        rest = &lines[next];
        next += 1;
    }
    let rest = rest.trim_start();
    if rest.starts_with('.') {
        Some(".")
    } else if rest.starts_with("->") {
        Some("->")
    } else {
        None
    }
}
