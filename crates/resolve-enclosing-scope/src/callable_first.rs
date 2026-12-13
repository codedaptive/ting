//! `callable_first`: a scope's declarations of a name, methods and functions first.

use shared_model::Node;
use shared_model::NodeKind;

/// `found` with its methods and functions moved ahead of the rest, each group in its own order (the fork's
/// `callableFirst`, `name-matcher.ts:14281-14282`, a stable sort): a scope that declares a name both as a method and
/// as something else (a Scala `val`, a nested class) is called through the method.
pub(crate) fn callable_first<'a>(found: impl IntoIterator<Item = &'a Node>) -> Vec<&'a Node> {
    let mut found: Vec<&Node> = found.into_iter().collect();
    found.sort_by_key(|c| !matches!(c.kind, NodeKind::Method | NodeKind::Function));
    found
}
