//! `SwiftTypes::nearest_overrides`: the inherited candidates no other candidate overrides.

use std::collections::HashSet;

use resolve_swift_paths::Chain;
use crate::swift_types::SwiftTypes;
use shared_model::Node;

impl SwiftTypes<'_> {
    /// The inherited candidates no other candidate overrides (fork `nearestOverrides`): a member whose owner is a
    /// supertype of another candidate's owner drops out, so `Middle.make` stays and `Base.make` goes for
    /// `Leaf: Middle: Base`. Each owner is a supertype in `chain`, and what it inherits is the same walk from that
    /// supertype's own nodes. Owners neither of which inherits from the other both stay.
    pub fn nearest_overrides(&self, inherited: Vec<Node>, chain: &Chain) -> Vec<Node> {
        let owner_key = |n: &Node| {
            self.member_type_path(n)
                .and_then(|owner| self.chain_key(&owner, chain))
        };
        let keys: Vec<Option<String>> = inherited.iter().map(owner_key).collect();
        let mut owners: Vec<Option<String>> = Vec::new();
        for k in &keys {
            if !owners.contains(k) {
                owners.push(k.clone());
            }
        }
        if owners.len() < 2 {
            return inherited;
        }
        let ancestors: Vec<HashSet<String>> = owners
            .iter()
            .map(|o| match o {
                None => HashSet::new(),
                Some(o) => {
                    let nodes = chain
                        .iter()
                        .find(|(p, _)| p == o)
                        .map_or(Vec::new(), |(_, n)| n.clone());
                    self.swift_supertype_chain(&nodes, o)
                        .into_iter()
                        .map(|(p, _)| p)
                        .collect()
                }
            })
            .collect();
        let overridden: HashSet<&String> = owners
            .iter()
            .enumerate()
            .filter_map(|(i, o)| {
                let o = o.as_ref()?;
                let below = (0..owners.len()).any(|j| j != i && ancestors[j].contains(o));
                below.then_some(o)
            })
            .collect();
        inherited
            .into_iter()
            .zip(keys)
            .filter(|(_, k)| !k.as_ref().is_some_and(|k| overridden.contains(k)))
            .map(|(n, _)| n)
            .collect()
    }
}
