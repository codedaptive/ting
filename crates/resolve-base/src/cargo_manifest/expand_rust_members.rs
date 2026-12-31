use super::cargo_glob::{CargoGlob, CargoGlobError};
use crate::context::ResolutionContext;
use std::collections::HashSet;

const MAX_GLOB_WALK_DEPTH: usize = 5;
const SKIP_DIRS: &[&str] = &["target", "node_modules", ".git", "dist", "build"];

fn glob_char(c: char) -> bool {
    matches!(c, '*' | '?' | '[' | ']' | '{' | '}' | '!')
}

fn walk_depth(rest: &str) -> usize {
    if rest.contains("**") || rest.contains(['{', '!', '(', '[', '\\']) {
        return MAX_GLOB_WALK_DEPTH;
    }
    rest.trim_end_matches('/')
        .matches('/')
        .count()
        .min(MAX_GLOB_WALK_DEPTH)
}

fn walk(
    dir: &str,
    depth: usize,
    max_depth: usize,
    matcher: &CargoGlob,
    ctx: &dyn ResolutionContext,
    out: &mut Vec<String>,
) {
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
        if depth < max_depth {
            walk(&rel, depth + 1, max_depth, matcher, ctx, out);
        }
    }
}

fn expand_glob(member: &str, first_glob: usize, ctx: &dyn ResolutionContext) -> Vec<String> {
    let mut out = Vec::new();
    let matcher = match CargoGlob::new(member) {
        Ok(matcher) => matcher,
        Err(CargoGlobError::TooLong { .. }) => return out,
        Err(CargoGlobError::Throws { .. }) => return out,
    };
    let (prefix, rest) = match member[..first_glob].rfind('/') {
        Some(i) => (&member[..i], &member[i + 1..]),
        None => ("", member),
    };
    walk(
        if prefix == "." { "" } else { prefix },
        0,
        walk_depth(rest),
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
            || crate::paths::escapes_root(&crate::paths::normalize_path(&norm))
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
