//! `glob_step`: the glob states a folder name leads to.

use std::collections::BTreeSet;
use regex::Regex;
use super::compile_glob::compile_glob;

/// Folders no wildcard matches: installed packages.
const SKIP_DIRS: [&str; 2] = ["node_modules", "bower_components"];
/// Folders a `**` doesn't descend into either, as pnpm's default ignores don't: their fixture packages are no members.
const GLOBSTAR_SKIP_DIRS: [&str; 2] = ["test", "tests"];

/// The states a folder named `name` leads to from `states`. `walking` skips what pnpm's walk skips: a wildcard never
/// matches a dot-folder or one of `SKIP_DIRS`, and a `**` none of `GLOBSTAR_SKIP_DIRS`; a folder a glob names
/// literally is always entered.
pub(super) fn glob_step(
    glob: &[GlobSegment],
    states: &BTreeSet<usize>,
    name: &str,
    walking: bool,
) -> BTreeSet<usize> {
    let hidden = walking && (name.starts_with('.') || SKIP_DIRS.contains(&name));
    let mut next = BTreeSet::new();
    for &i in states {
        let Some(seg) = glob.get(i) else { continue };
        if seg.globstar {
            if !hidden && !(walking && GLOBSTAR_SKIP_DIRS.contains(&name)) {
                next.insert(i);
            }
        } else if let Some(re) = &seg.re {
            if !hidden && re.is_match(name) {
                next.insert(i + 1);
            }
        } else if seg.text == name {
            next.insert(i + 1);
        }
    }
    glob_closure(glob, next)
}

/// `states` plus the state after every `**` that may match nothing, followed through consecutive `**` segments.
pub(super) fn glob_closure(glob: &[GlobSegment], mut states: BTreeSet<usize>) -> BTreeSet<usize> {
    for start in states.clone() {
        let mut j = start;
        while glob.get(j).is_some_and(|s| s.globstar) {
            states.insert(j + 1);
            j += 1;
        }
    }
    states
}

/// A glob's folder segment: literal text, a pattern with `*`, `?` or `{a,b}` within one folder name, or `**` across
/// folders.
#[derive(Debug)]
pub(super) struct GlobSegment {
    pub text: String,
    /// `**`: any number of folders, none included.
    pub globstar: bool,
    /// The segment has a wildcard (`**` or a pattern).
    pub wildcard: bool,
    /// The pattern as a regex over one folder name; `None` for literal text and `**`.
    pub re: Option<Regex>,
}

/// Whether a negated glob's pattern (`**/example`, `examples/with-*`) matches the member directory `dir`.
pub(super) fn workspace_glob_matches(pattern: &str, dir: &str) -> bool {
    let norm = pattern.replace('\\', "/");
    let glob = compile_glob(norm.trim_end_matches('/'));
    let mut states = glob_closure(&glob, BTreeSet::from([0]));
    for name in dir.split('/').filter(|s| !s.is_empty() && *s != ".") {
        states = glob_step(&glob, &states, name, false);
        if states.is_empty() {
            return false;
        }
    }
    states.contains(&glob.len())
}
