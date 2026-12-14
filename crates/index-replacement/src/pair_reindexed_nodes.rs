//! `pair_reindexed_nodes`: which node replaces which when a file is extracted again.

use std::collections::{BTreeMap, HashMap};

use shared_model::Node;

/// The keys that tell a file's nodes apart across a re-extraction, coarsest first: (kind, name) settles a name the
/// file defines once; a name defined more than once (the same method on two classes, overloads) is split by
/// qualified name, then by signature.
const TIERS: [fn(&Node) -> String; 3] = [
    |n| format!("{}\0{}", n.kind.as_str(), n.name),
    |n| n.qualified_name.clone(),
    |n| n.signature.clone().unwrap_or_default(),
];

/// The fork's `pairReindexedNodes`: old id to new id for each node of `prior` (a file's nodes before it was
/// extracted again) that one node of `next` replaces. Ids embed the start line, so they cannot be compared across
/// an edit. Each tier splits the groups the one before left ambiguous, and a group down to one node on each side is
/// a pair. Nodes still alike after every tier pair by position, but only when both sides have as many of them.
/// Anything else stays unpaired: the caller re-resolves its edges from their original reference rather than
/// handing them all to whichever same-named node comes last.
pub(super) fn pair_reindexed_nodes(prior: &[Node], next: &[Node]) -> HashMap<String, String> {
    let mut pairs = HashMap::new();
    let before: Vec<&Node> = prior.iter().collect();
    let after: Vec<&Node> = next.iter().collect();
    pair_groups(&before, &after, 0, &mut pairs);
    pairs
}

fn pair_groups(before: &[&Node], after: &[&Node], tier: usize, pairs: &mut HashMap<String, String>) {
    let key = TIERS[tier];
    let after_groups = group(after, key);
    for (k, group_before) in group(before, key) {
        let Some(group_after) = after_groups.get(&k) else {
            continue;
        };
        if let ([one_before], [one_after]) = (group_before.as_slice(), group_after.as_slice()) {
            pairs.insert(one_before.id.clone(), one_after.id.clone());
        } else if tier + 1 < TIERS.len() {
            pair_groups(&group_before, group_after, tier + 1, pairs);
        } else if group_before.len() == group_after.len() {
            let (mut a, mut b) = (group_before, group_after.clone());
            a.sort_by_key(|n| (n.start_line, n.start_column));
            b.sort_by_key(|n| (n.start_line, n.start_column));
            for (old, new) in a.iter().zip(&b) {
                pairs.insert(old.id.clone(), new.id.clone());
            }
        }
    }
}

/// `nodes` grouped by `key`, each group in the order given. A sorted map, so the walk does not depend on hashing.
fn group<'a>(nodes: &[&'a Node], key: fn(&Node) -> String) -> BTreeMap<String, Vec<&'a Node>> {
    let mut groups: BTreeMap<String, Vec<&'a Node>> = BTreeMap::new();
    for node in nodes {
        groups.entry(key(node)).or_default().push(node);
    }
    groups
}
