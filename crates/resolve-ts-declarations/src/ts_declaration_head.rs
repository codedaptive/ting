//! `ts_declaration_head`: the first lines of a TS/JS declaration, joined.

use resolve_base_model::context::ResolutionContext;
use shared_model::Node;

/// The lines `start_line` to `start_line + 2` (1-based) of `decl`'s file, split at `\n` with any `\r` dropped, joined
/// by a space: what the fork reads as `lines.slice(n.startLine - 1, n.startLine + 2).join(' ')` to see a declaration's
/// head (`tsInjectsInstance`, `name-matcher.ts:30404-30405`; `tsReturnsItsArgument` :30732-30733). None when the file
/// cannot be read.
pub(crate) fn ts_declaration_head(decl: &Node, ctx: &dyn ResolutionContext) -> Option<String> {
    let source = ctx.read_file(&decl.file_path)?;
    let first = usize::try_from(decl.start_line).unwrap_or(0).saturating_sub(1);
    let head: Vec<&str> = source.split('\n').map(|l| l.strip_suffix('\r').unwrap_or(l)).skip(first).take(3).collect();
    Some(head.join(" "))
}
