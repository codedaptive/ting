//! Public signatures and local symbols constrain where a function can live.
use super::{Map, Model, Set, Site, UnitIndex};
use index_data::units::Units;
use shared_model::Node;
use shared_model::NodeKind;

pub(super) fn definitions(index: &UnitIndex, m: &mut Model) {
    let u = &index.units;
    let mut symbols: Map<_, Set<_>> = Map::new();
    for n in index.nodes.values() {
        let Some(unit) = u.folders.get(&n.file_path) else {
            continue;
        };
        if matches!(n.kind, NodeKind::Function | NodeKind::Method) {
            m.functions.insert(n.id.clone(), place(n, unit, u));
            if n.kind == NodeKind::Method {
                m.blocked.insert(n.id.clone());
            }
        }
        if !matches!(
            n.kind,
            NodeKind::Method | NodeKind::Import | NodeKind::File | NodeKind::Field | NodeKind::Parameter
        ) && !u.tests.contains(&n.file_path)
        {
            symbols.entry(unit).or_default().insert(&n.name);
        }
    }
    for (id, names) in &u.identifiers {
        let Some(f) = m.functions.get(id) else { continue };
        if let Some(bindings) = u.bindings.get(&f.file) {
            for name in names {
                if let Some(deps) = bindings.get(name) {
                    m.requires.entry(id.clone()).or_default().extend(deps.iter().cloned());
                }
            }
        }
        if names.iter().any(|name| {
            name != &index.nodes[id].name
                && (matches!(name.as_str(), "crate" | "super")
                    || symbols.get(&f.unit).is_some_and(|s| s.contains(name)))
        }) {
            m.requires.entry(id.clone()).or_default().insert(f.unit.clone());
        }
    }
    for imp in &u.imports {
        let (Some(a), Some(c)) = (u.folders.get(&imp.file), u.folders.get(&imp.target)) else {
            continue;
        };
        m.link(
            Site {
                file: imp.file.clone(),
                line: imp.line,
                column: None,
                unit: a.clone(),
                item: format!("{}::{}", imp.target, imp.name),
                test: u.tests.contains(&imp.file),
            },
            c,
            u,
        );
    }
}

pub(super) fn place(n: &Node, unit: &str, units: &Units) -> Site {
    Site {
        file: n.file_path.clone(),
        line: n.start_line,
        column: Some(n.start_column),
        unit: unit.to_owned(),
        item: format!("{}::{}", n.file_path, n.qualified_name),
        test: units.tests.contains(&n.file_path) || units.tests.contains(&n.id),
    }
}

impl Model {
    pub(super) fn link(&mut self, site: Site, to: &str, units: &Units) {
        let a = &site.unit;
        if a == to {
            return;
        }
        if site.test {
            self.test_deps.entry(a.clone()).or_default().insert(to.into());
        } else if !units.dependencies.contains_key(a) || units.dependencies[a].contains(to) {
            self.deps.entry(a.clone()).or_default().insert(to.into());
            self.evidence.entry((a.clone(), to.into())).or_default().insert(site);
        }
    }
}

/// An imported local callback can appear as a bare argument without a reference edge.
/// Its name in a function still rules out moving the definition out of this unit.
/// Neither the import nor the spelling alone counts as a use for ranking.
pub(super) fn local_references(index: &UnitIndex, imports: &Set<(&String, &String)>, model: &mut Model) {
    let mut local = Map::new();
    for &(file, target) in imports {
        let Some(def) = model.functions.get(target) else { continue };
        if index.units.folders.get(file) == Some(&def.unit) {
            local.entry(file).or_insert_with(Vec::new).push(&index.nodes[target]);
        }
    }
    for (id, names) in &index.units.identifiers {
        let Some(site) = model.functions.get(id) else { continue };
        for def in local.get(&site.file).into_iter().flatten() {
            if id != &def.id && names.contains(&def.name) {
                model.blocked.insert(def.id.clone());
            }
        }
    }
}
