use super::{chains, Candidate, Map, Model, Set, Site};
use index_data::units::Units;
use serde_json::json;

impl Model {
    pub fn findings(&mut self, units: &Units) -> Vec<Candidate> {
        let mut out = vec![];
        let reach = chains::reachable(&self.deps);
        self.compilation(&reach);
        self.deep(&reach, &mut out);
        for ((a, id), sites) in &self.uses {
            let Some(direct) = self.deps.get(a) else { continue };
            let first = sites.first().unwrap();
            let Some(c) = first
                .item
                .split_once("::")
                .and_then(|(file, _)| units.folders.get(file))
            else {
                continue;
            };
            if !direct.contains(c) || reach.get(c).is_some_and(|r| r.contains(a)) {
                continue;
            }
            let Some(incoming) = self.users.get(c) else { continue };
            let wrappers: Set<_> = direct
                .intersection(incoming)
                .filter(|b| !reach.get(*b).is_some_and(|r| r.contains(a))
                    && !reach.get(c).is_some_and(|r| r.contains(*b)))
                .filter_map(|b| self.wrappers.get(&(b.clone(), id.clone())))
                .flatten()
                .collect();
            let Some(wrapper) = wrappers.first() else { continue };
            out.push(Candidate {
                kind: "around",
                unit: a.clone(),
                items: vec![first.item.clone()],
                evidence: json!({"wrappers":wrappers,"target":c,"uses":sites}),
                weight: self.fan(a) * sites.len(),
                fix: format!("Use {}'s item {}.", wrapper.unit, wrapper.item),
            });
        }
        for (unit, effects) in &units.effects {
            let Some(users) = self.users.get(unit) else { continue };
            if effects.is_empty() || users.is_empty() {
                continue;
            }
            out.push(Candidate {
                kind: "hub",
                unit: unit.clone(),
                weight: self.fan(unit),
                items: effects
                    .iter()
                    .map(|e| e.2.clone())
                    .collect::<Set<_>>()
                    .into_iter()
                    .collect(),
                evidence: json!({"dependents":users,"effects":effects}),
                fix: format!(
                    "Move the traits to an interface unit. Wire {unit} as its implementation in the program."
                ),
            });
        }
        out.extend(units.public.iter().filter_map(|id| self.misplaced(id, &reach)));
        self.duplicates(units, &mut out);
        out
    }

    fn duplicates(&self, units: &Units, out: &mut Vec<Candidate>) {
        let mut groups: Map<_, Vec<&Site>> = Map::new();
        for (id, (hash, count)) in &units.bodies {
            if let Some(site) = self.functions.get(id).filter(|_| *count >= 25 && !hash.is_empty()) {
                groups.entry((hash, count)).or_default().push(site);
            }
        }
        for ((_, count), mut group) in groups {
            if group.len() < 2 {
                continue;
            }
            group.sort();
            let mut affected = Set::new();
            for site in &group {
                if !site.test {
                    affected.extend(self.affected.get(&site.unit).into_iter().flatten());
                } else {
                    affected.insert(&site.unit);
                }
            }
            let tests = group.iter().filter(|s| s.test).count();
            let class = if tests == group.len() {
                "test-setup"
            } else if tests > 0 {
                "test/library"
            } else {
                "library"
            };
            out.push(Candidate {
                kind: "duplicate",
                unit: group[0].unit.clone(),
                items: group.iter().map(|s| s.item.clone()).collect(),
                evidence: json!({"places":group,"class":class,"tokens":count}),
                weight: affected.len().max(1) * (group.len() - 1),
                fix: "Keep one copy in the lowest unit that covers every caller.".into(),
            });
        }
    }
}
