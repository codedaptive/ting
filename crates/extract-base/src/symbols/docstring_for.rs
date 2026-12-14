//! Combine configured preceding-comment selection with a language's body docstring.

use extract_base_context::Walker as _;
use crate::symbols::filtered_docstring;
use ::tree_sitter::Node;
use crate::context::NativeWalker;

pub fn docstring_for(node: Node, ctx: &NativeWalker) -> Option<String> {
    let anchor = ctx.extractor.hooks().declaration_wrapper(node).unwrap_or(node);
    let preceding = filtered_docstring(anchor, &ctx.walk_source(), &ctx.extractor.options());
    match (preceding, ctx.extractor.hooks().body_docstring(node, &ctx.walk_source())) {
        (Some(before), Some(body)) if !before.is_empty() && !body.is_empty() => Some(format!("{before}\n\n{body}")),
        (before, Some(body)) if !body.is_empty() => Some(body).or(before),
        (before, _) => before,
    }
}
