use index_data::units::Units;
use shared_model::facts::{FileFacts, FunctionFacts};
use graph_data::GraphError;
use graph_api::IndexRead;
use shared_model::EdgeKind;
use std::collections::BTreeMap;

#[derive(Default)]
pub(super) struct Facts {
    pub files: BTreeMap<String, FileFacts>,
    pub functions: BTreeMap<String, FunctionFacts>,
}

impl Facts {
    pub fn read(graph: &dyn IndexRead) -> Result<Self, GraphError> {
        let mut result = Self::default();
        for edge in graph.edges_of_kind(&[EdgeKind::Contains])? {
            let Some(mut data) = edge.metadata else { continue };
            if let Some(v) = data
                .remove("functionFacts")
                .and_then(|v| serde_json::from_value::<FunctionFacts>(v).ok())
                .filter(|f| f.version == shared_model::facts::FUNCTION_FACTS_VERSION)
            {
                result.functions.insert(edge.target, v);
            }
            if let Some(path) = edge.source.strip_prefix("file:") {
                if let Some(v) = data.remove("fileFacts").and_then(|v| serde_json::from_value(v).ok()) {
                    result.files.insert(path.into(), v);
                }
            }
        }
        Ok(result)
    }
}

pub(super) fn file(out: &mut Units, facts: &FileFacts, path: &str, unit: &str, test: bool) {
    if !test && !facts.effects.is_empty() {
        out.effects
            .entry(unit.into())
            .or_default()
            .extend(facts.effects.iter().map(|(l, f)| (path.into(), *l, f.clone())));
    }
    for (line, statement, _) in &facts.imports {
        out.imports_at
            .entry(path.into())
            .or_default()
            .extend(*line..*line + statement.lines().count() as u32);
    }
}

/// Keep the dependency named by the import, including aliases. Following the
/// definition through an intermediate crate would manufacture a bypass.
pub(super) fn rust(out: &mut Units, facts: &FileFacts, path: &str, unit: &str, keys: &BTreeMap<String, String>) {
    let bindings = out.bindings.entry(path.into()).or_default();
    for (key, dir) in keys {
        bindings
            .entry(key.clone())
            .or_default()
            .insert(refactor_units::folder(dir));
    }
    for (line, statement, public) in &facts.imports {
        let mut uses = resolve_scope_data::RustUses::default();
        for (_, _, tree) in resolve_rust_uses::use_statements(statement) {
            resolve_rust_uses::record_use(&mut uses, tree, 0, *public, None, &Default::default());
        }
        for (local, paths) in uses.paths {
            for p in paths {
                let Some(head) = p.segs.first() else { continue };
                let target = match keys.get(head) {
                    Some(dir) => refactor_units::folder(dir),
                    None if matches!(head.as_str(), "crate" | "self" | "super") => unit.to_owned(),
                    _ => continue,
                };
                bindings.entry(local.clone()).or_default().insert(target);
                if *public && !out.tests.contains(path) {
                    out.reexports
                        .insert((path.into(), *line, p.segs.last().unwrap().clone()), local.clone());
                }
            }
        }
    }
}

pub(super) fn manifests(rust: &resolve_scope_data::RustCrateGraph, out: &mut Units) {
    use refactor_units::folder;
    use std::collections::BTreeSet;
    for (dir, krate) in &rust.crates {
        let u = folder(dir);
        out.names.insert(
            u.clone(),
            BTreeSet::from([
                krate.name.clone(),
                krate.package.clone(),
                krate.package.replace('_', "-"),
            ]),
        );
        out.rust_imports
            .insert(u.clone(), krate.keys.values().map(|d| folder(d)).collect());
        out.dependencies
            .insert(u, krate.deps.iter().map(|d| folder(d)).collect());
    }
}

pub(super) fn is_test(path: &str) -> bool {
    shared_files::is_test_file(path)
        || path.rsplit('/').next() == Some("conftest.py")
        || path.contains("/src/contracts/")
        || path.ends_with("/src/contracts.rs")
}
