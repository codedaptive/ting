use super::GlobNode;
use std::collections::BTreeSet;

pub(super) fn glob_capture_slots<'a>(node: &'a GlobNode, arena: &'a [GlobNode]) -> Vec<usize> {
    let mut slots = BTreeSet::new();
    let mut pending = vec![(node, arena)];
    while let Some((node, arena)) = pending.pop() {
        match node {
            GlobNode::Program(nodes) => {
                if let Some(root) = nodes.first() {
                    pending.push((root, nodes));
                }
            }
            GlobNode::Reference(slot) => pending.push((&arena[*slot], arena)),
            GlobNode::Sequence(nodes) | GlobNode::Alternate(nodes) => {
                pending.extend(nodes.iter().map(|node| (node, arena)))
            }
            GlobNode::Capture { body, slot } | GlobNode::NamedCapture { body, slot, .. } => {
                slots.insert(*slot);
                pending.push((body, arena));
            }
            GlobNode::Look { body, .. }
            | GlobNode::LookBehind { body, .. }
            | GlobNode::Repeat { body, .. } => pending.push((body, arena)),
            _ => {}
        }
    }
    slots.into_iter().collect()
}
