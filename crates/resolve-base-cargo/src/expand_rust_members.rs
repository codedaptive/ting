//! The one Cargo crate map's member expansion: literal bypass, five-level DFS and discovery-ordered deduplication
//! (fork cargo-workspace.ts at 4fdda779).

use resolve_base_glob::{CargoGlob, CargoGlobError};
use resolve_base_model::context::ResolutionContext;
use std::collections::HashSet;

// Scope and framework share the one Cargo crate map's five-level walk (fork cargo-workspace.ts at 4fdda779).
const MAX_GLOB_WALK_DEPTH: usize = 5;
// Skip dependency, build and repository metadata directories, as in the fork; dot directories are also skipped below.
const SKIP_DIRS: &[&str] = &["target", "node_modules", ".git", "dist", "build"];

fn glob_char(c: char) -> bool {
    matches!(c, '*' | '?' | '[' | ']' | '{' | '}' | '!')
}

fn walk(
    dir: &str,
    depth: usize,
    matcher: &CargoGlob,
    ctx: &dyn ResolutionContext,
    out: &mut Vec<String>,
) {
    if depth > MAX_GLOB_WALK_DEPTH {
        return;
    }
    // ResolutionContext spells the root "", where the fork's filesystem context uses ".".
    for child in ctx.list_directories(dir) {
        if SKIP_DIRS.contains(&child.as_str()) || child.starts_with('.') {
            continue;
        }
        let rel = if dir.is_empty() {
            child
        } else {
            format!("{dir}/{child}")
        };
        if matcher.is_match(&rel) {
            out.push(rel.clone());
        }
        walk(&rel, depth + 1, matcher, ctx, out);
    }
}

fn expand_glob(member: &str, first_glob: usize, ctx: &dyn ResolutionContext) -> Vec<String> {
    let mut out = Vec::new();
    let matcher = match CargoGlob::new(member) {
        Ok(matcher) => matcher,
        // A fork bug: picomatch crashes on a pattern past its 65,536-unit limit; such a member matches nothing here
        // instead of aborting the workspace.
        Err(CargoGlobError::TooLong { .. }) => return out,
        // These inputs also crash the fork. Empty input is filtered out by its extractQuotedValues before expansion.
        Err(CargoGlobError::Throws { .. }) => return out,
    };
    let prefix = member[..first_glob]
        .rsplit_once('/')
        .map_or("", |(dir, _)| dir);
    walk(
        if prefix == "." { "" } else { prefix },
        0,
        &matcher,
        ctx,
        &mut out,
    );
    out
}

pub(super) fn expand_rust_members(members: &[String], ctx: &dyn ResolutionContext) -> Vec<String> {
    let mut expanded = Vec::new();
    let mut seen = HashSet::new();
    for member in members {
        let norm = member.replace('\\', "/");
        // A member outside the project is neither read nor listed (fork expandMembers at 4fdda779).
        if norm.starts_with('/')
            || resolve_base_paths::escapes_root(&resolve_base_paths::normalize_path(&norm))
        {
            continue;
        }
        let candidates = match member.find(glob_char) {
            Some(first) => expand_glob(member, first, ctx),
            None => vec![member.clone()],
        };
        for candidate in candidates {
            let replaced = candidate.replace('\\', "/");
            let cleaned = replaced.strip_suffix('/').unwrap_or(&replaced).to_string();
            if seen.insert(cleaned.clone()) {
                expanded.push(cleaned);
            }
        }
    }
    expanded
}
