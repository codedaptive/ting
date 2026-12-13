//! `holder_scope_at`: where a same-file object-literal holder can be seen from (fork name-matcher.ts:16022).

use crate::file_blocks::file_blocks;
use crate::holder_path::holder_path;
use crate::is_path_holder::is_path_holder;
use ::resolve_base::object_literal::line_at;
use ::resolve_base::source_text::is_plain_identifier;
use resolve_javascript::is_js_family;
use resolve_js_code_binds_name::js_code_binds_name;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::source_text::rust_byte_column;
use ::resolve_base::types::UnresolvedRef;
use ::shared::{Language, Node, NodeKind};

/// The lines of the JS-family function a reference sits in when that function binds `name` itself, a parameter or a
/// `var`/`let`/`const` above the reference (fork `jsFunctionLocalScope`, name-matcher.ts:13694-13709): the reference's
/// from-node, when it is a function or method whose lines hold the reference's and whose code binds `name`
/// (`js_code_binds_name`). `None` otherwise, a reference whose from-node is its file included. The fork memoises the
/// answer per context; here the from-node is read through the context on every call, and the costly part,
/// `js_code_binds_name`, answers from its own per-thread memo.
fn js_function_local_scope(name: &str, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Option<(u32, u32)> {
    if !is_js_family(r.language) || !is_plain_identifier(name) {
        return None;
    }
    let f = ctx.get_node_by_id(&r.from_node_id)?;
    (matches!(f.kind, NodeKind::Function | NodeKind::Method)
        && f.start_line <= r.line
        && f.end_line >= r.line
        && js_code_binds_name(name, &f, &r.file_path, r.line, ctx))
    .then_some((f.start_line, f.end_line))
}

/// The innermost block around the holder's start, as its `{` and `}` offsets, and the reference's offset, both in
/// the holder's file read with comments and string contents blanked (fork `jsBlockIndex`, `jsOffset`, `jsBlockAt`,
/// name-matcher.ts:16027-16030). The index comes from `file_blocks`, so the file is blanked and indexed once while
/// its text stays the same. `None` for an unreadable file or a holder at the file's top level.
fn holder_block(holder: &Node, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Option<((usize, usize), usize)> {
    let index = file_blocks(&holder.file_path, &ctx.read_file(&holder.file_path)?);
    let lines = ctx.read_lines(&holder.file_path)?;
    let offset = |line: u32, column: u32| {
        index.offset(usize::try_from(line).unwrap_or(usize::MAX), rust_byte_column(line_at(&lines, line), column))
    };
    let block = index.block_at(offset(holder.start_line, holder.start_column))?;
    Some((block, offset(r.line, r.column)))
}

/// Where a holder in the reference's own file can be seen from (fork `holderScopeAt`, name-matcher.ts:16014-16039),
/// as the depth to rank holders by: `Some(Some(open))`, the `{` offset of the block a declared TypeScript, TSX,
/// JavaScript or JSX holder sits in, when the reference lies strictly inside that block; `Some(None)` for the whole
/// file, a holder at the top level, a path hung by assignment (a property of its root object wherever that is), or a
/// component's script, whose file's template braces are no blocks. `None` when the reference cannot see it: outside
/// its block, or in a function that binds the holder path's root name itself, unless the holder is declared within
/// that function's lines. The fork's `viaGlobal` branch, which skips the binding check for a call written on
/// `window`, is not ported: no caller here writes one.
pub(crate) fn holder_scope_at(holder: &Node, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Option<Option<usize>> {
    let mut depth = None;
    let js_ts = matches!(holder.language, Language::Typescript | Language::Tsx | Language::Javascript | Language::Jsx);
    if !is_path_holder(holder) && js_ts {
        if let Some(((open, close), at)) = holder_block(holder, r, ctx) {
            if at <= open || at >= close {
                return None;
            }
            depth = Some(open);
        }
    }
    let path = holder_path(holder);
    let root = path.split('.').next().unwrap_or("");
    let local = js_function_local_scope(root, r, ctx);
    let declared_within = |(start, end): (u32, u32)| {
        holder.file_path == r.file_path && holder.start_line >= start && holder.start_line <= end
    };
    if local.is_some_and(|scope| !declared_within(scope)) {
        return None;
    }
    Some(depth)
}
