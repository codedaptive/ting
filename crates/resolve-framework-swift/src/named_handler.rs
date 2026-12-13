//! Resolve a Vapor handler named by its owner type path, including dotted extensions.

use crate::enclosing_type::enclosing_type;
use crate::one_owners_method::one_owners_method;
use crate::one_owners_method::owner_of;
use ::resolve_base_model::context::ResolutionContext;
use ::shared_model::Node;

fn in_extension(
    node: &Node,
    tail: &str,
    declared: &regex::Regex,
    ctx: &dyn ResolutionContext,
) -> bool {
    if owner_of(node) != tail {
        return false;
    }
    let Some(owner) = enclosing_type(
        &node.file_path,
        node.start_line,
        node.end_line,
        Some(tail),
        ctx,
    ) else {
        return false;
    };
    let head = ctx
        .read_file(&node.file_path)
        .unwrap_or_default()
        .lines()
        .skip(usize::try_from(owner.start_line.saturating_sub(1)).unwrap_or_default())
        .take(3)
        .collect::<Vec<_>>()
        .join(" ");
    declared.is_match(&head)
}

pub(crate) fn named_handler(
    type_path: &str,
    _method: &str,
    callables: &[Node],
    ctx: &dyn ResolutionContext,
) -> Option<String> {
    let full = type_path.replace('.', "::");
    let exact: Vec<Node> = callables
        .iter()
        .filter(|node| owner_of(node) == full)
        .cloned()
        .collect();
    if !exact.is_empty() {
        return one_owners_method(&exact, owner_of, ctx);
    }
    let nested: Vec<Node> = callables
        .iter()
        .filter(|node| owner_of(node).ends_with(&format!("::{full}")))
        .cloned()
        .collect();
    if !nested.is_empty() {
        return one_owners_method(&nested, owner_of, ctx);
    }
    let tail = type_path.rsplit('.').next()?;
    // Dotted extension nodes may expose only the tail owner; inspect the declaration to recover the full path.
    if type_path.contains('.') {
        let declared = ::resolve_base_cache::cached_regex::cached_regex(&format!(
            r"(?-u:\b)extension\s+{}(?-u:\b)",
            type_path
                .split('.')
                .map(regex::escape)
                .collect::<Vec<_>>()
                .join(r"\s*\.\s*")
        ))?;
        let extensions: Vec<Node> = callables
            .iter()
            .filter(|node| in_extension(node, tail, &declared, ctx))
            .cloned()
            .collect();
        return one_owners_method(&extensions, owner_of, ctx);
    }
    let candidates: Vec<Node> = callables
        .iter()
        .filter(|node| owner_of(node).ends_with(&format!("::{tail}")))
        .cloned()
        .collect();
    one_owners_method(&candidates, owner_of, ctx)
}
