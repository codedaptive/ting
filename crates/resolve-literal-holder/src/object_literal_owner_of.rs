//! `object_literal_owner_of`: the object literal a function node is a member of (fork name-matcher.ts:15737).

use crate::is_object_literal_owner::is_object_literal_owner;
use crate::js_block_index::JsBlockIndex;
use resolve_javascript::is_js_family;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::object_literal::holder_extent;
use ::resolve_base::object_literal::range_within;
use ::resolve_base::source_text::rust_byte_column;
use ::shared::Node;
use ::shared::NodeKind;

/// The holder a JS-family function is qualified under (fork `literalPlaceOf`, name-matcher.ts:15685-15700): the
/// constant or variable its qualified name's parent names, in its file, holding an object literal, and whose range
/// holds the function's. `None` for every other function.
fn literal_holder_of(n: &Node, ctx: &dyn ResolutionContext) -> Option<Node> {
    if n.kind != NodeKind::Function || !is_js_family(n.language) {
        return None;
    }
    let parent = n.qualified_name.rfind("::").filter(|&cut| cut > 0).map(|cut| &n.qualified_name[..cut])?;
    ctx.get_nodes_by_qualified_name(parent).into_iter().find(|o| {
        o.file_path == n.file_path && o.id != n.id && is_object_literal_owner(o) && range_within(n, o)
    })
}

/// Whether `n` is written in a block below the literal `holder` holds rather than in the literal's own braces (fork
/// `blockBelowLiteral`, name-matcher.ts:15713-15734, read as "is its block non-null"): the innermost `{…}` around
/// `n`'s start in the holder's own text lies inside another block. Only a literal's direct members sit in its own
/// braces; a function in a nested object's method, under a computed key or in a callback a member passes on is an
/// ordinary local of its block. An unreadable holder text counts as no block.
fn is_below_literal(n: &Node, holder: &Node, ctx: &dyn ResolutionContext) -> bool {
    let Some((lines, _, code)) = holder_extent(holder, ctx) else {
        return false;
    };
    let index = JsBlockIndex::read(&code);
    let line = lines
        .get(usize::try_from(n.start_line.saturating_sub(1)).unwrap_or(usize::MAX))
        .map_or("", String::as_str);
    let column = rust_byte_column(line, n.start_column);
    let column = if n.start_line == holder.start_line {
        column.saturating_sub(rust_byte_column(line, holder.start_column))
    } else {
        column
    };
    let row = usize::try_from(n.start_line - holder.start_line + 1).unwrap_or(usize::MAX);
    index
        .block_at(index.offset(row, column))
        .is_some_and(|(open, _)| index.block_at(open).is_some())
}

/// The object literal a JS-family function node is a direct member of, as its holder (fork `objectLiteralOwnerOf`,
/// name-matcher.ts:15737-15740): the holder `literal_holder_of` finds, when `n` is not written in a block below the
/// literal. `None` otherwise. The fork memoises the answer per context and keeps the holder's blocks in its per-file
/// scan; this reads them on every call.
pub(crate) fn object_literal_owner_of(n: &Node, ctx: &dyn ResolutionContext) -> Option<Node> {
    literal_holder_of(n, ctx).filter(|holder| !is_below_literal(n, holder, ctx))
}
