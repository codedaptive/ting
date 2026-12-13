use super::super::GlobNode;
use super::GlobCaptures;
use std::collections::BTreeSet;
use std::collections::HashMap;

/// Named groups may share a name only when a common disjunction places them in different alternatives.
pub(in super::super) fn collect_glob_captures(node: &GlobNode) -> GlobCaptures {
    let mut captures = GlobCaptures {
        slots: BTreeSet::new(),
        names: HashMap::new(),
        valid: true,
    };
    let mut paths = vec![(0usize, 0usize, 0usize)];
    let mut alternative = 0;
    let mut pending = vec![(node, &[][..], 0)];
    while let Some((node, arena, path)) = pending.pop() {
        match node {
            GlobNode::Program(nodes) => {
                if let Some(root) = nodes.first() {
                    pending.push((root, nodes, path));
                }
            }
            GlobNode::Reference(slot) => pending.push((&arena[*slot], arena, path)),
            GlobNode::Sequence(nodes) => {
                pending.extend(nodes.iter().map(|node| (node, arena, path)))
            }
            GlobNode::Alternate(nodes) => {
                alternative += 1;
                for (branch, node) in nodes.iter().enumerate() {
                    let next = paths.len();
                    paths.push((path, alternative, branch));
                    pending.push((node, arena, next));
                }
            }
            GlobNode::Capture { body, slot } => {
                captures.slots.insert(*slot);
                pending.push((body, arena, path));
            }
            GlobNode::NamedCapture { body, slot, name } => {
                captures.slots.insert(*slot);
                captures.valid &= name.first().is_some_and(|u| !matches!(u, 48..=57));
                let peers = captures.names.entry(name.clone()).or_default();
                captures.valid &= peers.iter().all(|(_, peer)| disjoint(&paths, path, *peer));
                peers.push((*slot, path));
                pending.push((body, arena, path));
            }
            GlobNode::Repeat { body, .. }
            | GlobNode::Look { body, .. }
            | GlobNode::LookBehind { body, .. } => pending.push((body, arena, path)),
            _ => {}
        }
    }
    captures
}

fn disjoint(paths: &[(usize, usize, usize)], mut left: usize, mut right: usize) -> bool {
    let mut branches = HashMap::new();
    while left != 0 {
        let (parent, alternative, branch) = paths[left];
        branches.insert(alternative, branch);
        left = parent;
    }
    while right != 0 {
        let (parent, alternative, branch) = paths[right];
        if branches
            .get(&alternative)
            .is_some_and(|left| *left != branch)
        {
            return true;
        }
        right = parent;
    }
    false
}
