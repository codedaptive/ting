//! `expand_workspace_glob`: the member directories a workspace glob matches.

use std::collections::BTreeSet;

use super::compile_glob::compile_glob;
use super::glob_step::glob_closure;
use super::glob_step::glob_step;
use resolve_base_model::context::ResolutionContext;
use resolve_base_paths::join_path;

/// How far a `**` reaches below the glob's literal prefix, and how many folders one glob reads.
const GLOBSTAR_MAX_DEPTH: usize = 8;
const GLOB_DIR_BUDGET: usize = 10_000;

/// Expands a workspace glob to the member directories it matches, nearest first: `packages/*`, `packages/plugin-*`,
/// `apps/*/web`, `{apps,libs}/*`, and the nested members of `packages/**/*`. Breadth-first with sorted names, so a
/// member nearer the root wins a package name a deeper copy also declares. `tools/**` is `tools` too.
/// Cargo uses its own five-level DFS (`expand_rust_members`, fork cargo-workspace.ts at 4fdda779).
pub(crate) fn expand_workspace_glob(ctx: &dyn ResolutionContext, pattern: &str) -> Vec<String> {
    let norm = pattern.replace('\\', "/");
    let norm = norm.trim_end_matches('/');
    let glob = compile_glob(norm);
    let Some(first) = glob.iter().position(|seg| seg.wildcard) else {
        return vec![norm.to_string()];
    };
    let base = glob[..first]
        .iter()
        .map(|s| s.text.as_str())
        .collect::<Vec<_>>()
        .join("/");
    let start = glob_closure(&glob, BTreeSet::from([first]));
    let mut out = if start.contains(&glob.len()) {
        vec![if base.is_empty() {
            ".".into()
        } else {
            base.clone()
        }]
    } else {
        vec![]
    };
    let mut level = vec![(base, start)];
    let mut read = 0;
    for _ in 0..=GLOBSTAR_MAX_DEPTH {
        if level.is_empty() {
            break;
        }
        let mut next = Vec::new();
        for (rel, states) in &level {
            read += 1;
            if read > GLOB_DIR_BUDGET {
                return out;
            }
            for name in ctx.list_directories(rel) {
                let advanced = glob_step(&glob, states, &name, true);
                if advanced.is_empty() {
                    continue;
                }
                let child = join_path(rel, &name);
                if advanced.contains(&glob.len()) {
                    out.push(child.clone());
                }
                if advanced.iter().any(|&state| state < glob.len()) {
                    next.push((child, advanced));
                }
            }
        }
        level = next;
    }
    out
}
