//! `longest_declaration`: the class declaration among same-named nodes.

use shared_model::Node;

/// The node spanning the most lines, the first of those that tie: a class declaration rather than its forward
/// declaration (`TFoo = class;`, which names no members or ancestors) (the fork's `declarationOf`,
/// pascal-scope.ts:715-723).
pub fn longest_declaration<'a>(classes: impl IntoIterator<Item = &'a Node>) -> Option<&'a Node> {
    let span = |n: &Node| i64::from(n.end_line) - i64::from(n.start_line);
    let mut best: Option<&Node> = None;
    for c in classes {
        if best.is_none_or(|b| span(c) > span(b)) {
            best = Some(c);
        }
    }
    best
}
