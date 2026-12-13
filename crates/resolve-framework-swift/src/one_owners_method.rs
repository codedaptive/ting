//! Choose among one owner's handler overloads, preferring an opening-line `Request` parameter match.

use ::resolve_base_model::context::ResolutionContext;
use ::shared_model::Node;
use regex::Regex;
use std::sync::LazyLock;

/// A parameter list opening with a parameter of type `Request`, with or without an argument label.
static REQUEST_PARAMETER: LazyLock<Result<Regex, regex::Error>> = LazyLock::new(|| {
    Regex::new(r"\(\s*(?:[A-Za-z0-9_]+\s+)?[A-Za-z0-9_]+\s*:\s*Request(?-u:\b)")
});

fn takes_request(node: &Node, ctx: &dyn ResolutionContext) -> bool {
    let Some(text) = ctx.read_file(&node.file_path) else {
        return false;
    };
    // Probe at most three declaration lines so overload selection does not scan an entire handler body.
    let head = text
        .lines()
        .skip(usize::try_from(node.start_line.saturating_sub(1)).unwrap_or_default())
        .take(
            usize::try_from(
                node.end_line
                    .min(node.start_line.saturating_add(2))
                    .saturating_sub(node.start_line)
                    .saturating_add(1),
            )
            .unwrap_or_default(),
        )
        .collect::<Vec<_>>()
        .join(" ");
    REQUEST_PARAMETER
        .as_ref()
        .is_ok_and(|pattern| pattern.is_match(&head))
}

pub(crate) fn one_owners_method(
    candidates: &[Node],
    owner_of: impl Fn(&Node) -> String,
    ctx: &dyn ResolutionContext,
) -> Option<String> {
    let owner = owner_of(candidates.first()?);
    if candidates.iter().any(|node| owner_of(node) != owner) {
        return None;
    }
    if candidates.len() == 1 {
        return Some(candidates[0].id.clone());
    }
    candidates
        .iter()
        .filter(|node| takes_request(node, ctx))
        .min_by_key(|node| node.start_line)
        .or_else(|| candidates.iter().min_by_key(|node| node.start_line))
        .map(|node| node.id.clone())
}

/// The owner path of a node's qualified name: everything before its last `::`, or empty when there is none.
pub(crate) fn owner_of(node: &Node) -> String {
    node.qualified_name
        .rsplit_once("::")
        .map_or("", |(owner, _)| owner)
        .to_string()
}
