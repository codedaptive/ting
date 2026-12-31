use crate::driver::go::syntax::go_result_text;
use ::shared::{Node, NodeKind};
use std::collections::BTreeSet;

pub(crate) fn return_type_reach_go(
    kind: NodeKind,
    sides: &[Vec<&Node>; 2],
    old_empty: bool,
    new_empty: bool,
) -> bool {
    if kind == NodeKind::Function && old_empty != new_empty {
        return true;
    }
    let missing = old_empty || new_empty || sides.iter().flatten().any(|node| {
        node.return_type.as_deref().is_none_or(str::is_empty)
    });
    missing && results(&sides[0]) != results(&sides[1])
}

fn results<'a>(nodes: &[&'a Node]) -> BTreeSet<Vec<&'a str>> {
    nodes
        .iter()
        .filter_map(|node| node.signature.as_deref())
        .map(|signature| (0..).map_while(|i| go_result_text(signature, i)).collect::<Vec<_>>())
        .filter(|list| !list.is_empty())
        .collect()
}
