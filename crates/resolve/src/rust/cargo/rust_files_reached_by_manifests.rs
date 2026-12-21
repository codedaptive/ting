use std::collections::BTreeSet;

use super::workspace_dependencies::workspace_dependencies;
use super::workspace_member_dirs::workspace_member_dirs;
use super::{rust_crate_dir_of, rust_crate_graph_of, RustCrateGraph};
use crate::rust::{RustCx, RustMemo};
use ::resolve_base::cargo_manifest::{rust_manifest_dependencies, DependencyKind};
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::module_config::{config_file_entry, ModuleConfigEntries};
use ::resolve_base::paths::{dir_of, join_path};

pub fn rust_files_reached_by_manifests(
    changed: &[String],
    recorded: &ModuleConfigEntries,
    before: &dyn ResolutionContext,
    after: &dyn ResolutionContext,
    rust_files: &[String],
) -> BTreeSet<String> {
    let mut dirs = BTreeSet::new();
    for path in changed.iter().filter(|p| *p == "Cargo.toml" || p.ends_with("/Cargo.toml")) {
        if before.read_file(path).is_none() || recorded.get(path) != Some(&config_file_entry(before, path)) {
            return rust_files.iter().cloned().collect();
        }
        dirs.insert(dir_of(path).to_owned());
    }
    if dirs.is_empty() {
        return BTreeSet::new();
    }

    let old_memo = RustMemo::default();
    let new_memo = RustMemo::default();
    let old = RustCx { ctx: before, memo: &old_memo };
    let new = RustCx { ctx: after, memo: &new_memo };
    let mut keys = BTreeSet::new();
    if dirs.contains("") {
        let [previous, current] = [old, new].map(|cx| BTreeSet::from_iter(workspace_member_dirs(cx)));
        dirs.extend(previous.symmetric_difference(&current).cloned());
        let left = workspace_dependencies(&before.read_file("Cargo.toml").unwrap_or_default());
        let right = workspace_dependencies(&after.read_file("Cargo.toml").unwrap_or_default());
        keys.extend(left.keys().chain(right.keys()).filter(|k| left.get(*k) != right.get(*k)).cloned());
    }

    let mut files = BTreeSet::new();
    for cx in [old, new] {
        let graph = rust_crate_graph_of(cx);
        let reached = reached_dirs(cx.ctx, &graph, &dirs, &keys);
        files.extend(rust_files.iter().filter(|file| {
            rust_crate_dir_of(file, &graph).is_none_or(|dir| reached.contains(&dir))
        }).cloned());
    }
    files
}

fn reached_dirs(
    ctx: &dyn ResolutionContext,
    graph: &RustCrateGraph,
    dirs: &BTreeSet<String>,
    keys: &BTreeSet<String>,
) -> BTreeSet<String> {
    let mut seeds: BTreeSet<_> = graph.crates.keys().filter(|dir| dirs.contains(*dir)).cloned().collect();
    if !keys.is_empty() {
        for dir in graph.crates.keys() {
            let text = ctx.read_file(&join_path(dir, "Cargo.toml")).unwrap_or_default();
            if rust_manifest_dependencies(&text).iter().any(|d| {
                d.kind != DependencyKind::Workspace && d.workspace && keys.contains(&d.key)
            }) {
                seeds.insert(dir.clone());
            }
        }
    }
    graph.reach.iter()
        .filter(|(_, reach)| !reach.is_disjoint(&seeds))
        .map(|(dir, _)| dir.clone())
        .collect()
}
