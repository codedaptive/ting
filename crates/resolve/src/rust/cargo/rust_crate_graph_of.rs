//! `rust_crate_graph_of`: read the project's crate graph from its manifests.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use super::add_crate::add_crate;
use super::cargo_workspace_crate_map::cargo_workspace_crate_map;
use super::crate_dependency_dir::crate_dependency_dir;
use ::resolve_base::cargo_manifest::DependencyKind;
use super::graph_build::GraphBuild;
use ::resolve_base::cargo_manifest::ManifestDependency;
use super::rust_crate_graph::RustCrateGraph;
use ::resolve_base::cargo_manifest::rust_manifest_dependencies;
use super::workspace_dependencies::workspace_dependencies;
use crate::rust::RustCx;

/// Each crate's directory → itself and every crate it reaches through `[dependencies]`, transitively.
fn reach_of(graph: &RustCrateGraph) -> BTreeMap<String, BTreeSet<String>> {
    let mut reach = BTreeMap::new();
    for dir in graph.crates.keys() {
        let mut seen = BTreeSet::from([dir.clone()]);
        let mut pending = vec![dir.clone()];
        while let Some(next) = pending.pop() {
            for to in graph.crates.get(&next).map(|c| c.deps.clone()).unwrap_or_default() {
                if seen.insert(to.clone()) {
                    pending.push(to);
                }
            }
        }
        reach.insert(dir.clone(), seen);
    }
    reach
}

/// Reads the dependencies of the crate at `dir`, recording the project crates among them by the name code writes for
/// each: the dependency's key when it is renamed (`package = "…"`, written on it or, for `workspace = true`, on the
/// workspace's entry), else the depended-on crate's own name.
fn read_dependencies(cx: RustCx, dir: &str, inherited: &BTreeMap<String, ManifestDependency>, build: &mut GraphBuild) {
    let text = build.manifests.get(dir).cloned().unwrap_or_default();
    for dep in rust_manifest_dependencies(&text).iter().filter(|d| d.kind != DependencyKind::Workspace) {
        let shared = if dep.workspace { inherited.get(&dep.key) } else { None };
        let Some(to) = crate_dependency_dir(cx, dir, dep, shared, build).filter(|to| to != dir) else {
            continue;
        };
        let key = if dep.renamed || shared.is_some_and(|s| s.renamed) {
            dep.key.clone()
        } else {
            build.graph.crates.get(&to).map_or_else(|| dep.key.clone(), |c| c.name.clone())
        };
        if let Some(c) = build.graph.crates.get_mut(dir) {
            c.keys.insert(key, to.clone());
            if dep.kind == DependencyKind::Normal {
                c.deps.insert(to);
            }
        }
    }
}

pub(crate) fn rust_crate_graph_of(cx: RustCx) -> Arc<RustCrateGraph> {
    if let Some(hit) = cx.memo.graph.get("") {
        return hit;
    }
    let mut build = GraphBuild::default();
    add_crate(cx, "", &mut build);
    for (_, dir) in cargo_workspace_crate_map(cx).iter() {
        let dir = dir.strip_prefix("./").unwrap_or(dir);
        add_crate(cx, if dir == "." { "" } else { dir }, &mut build);
    }
    let root_manifest = cx.ctx.read_file("Cargo.toml").unwrap_or_default();
    let inherited = workspace_dependencies(&root_manifest);
    let mut i = 0;
    while i < build.queue.len() {
        let dir = build.queue[i].clone();
        read_dependencies(cx, &dir, &inherited, &mut build);
        i += 1;
    }
    let mut graph = build.graph;
    graph.reach = reach_of(&graph);
    cx.memo.graph.put(String::new(), Arc::new(graph))
}
