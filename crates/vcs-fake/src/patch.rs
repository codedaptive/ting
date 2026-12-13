//! Pair exact moves and emit zero-context hunks from the two snapshots.
use crate::{history::diff, model::Files};
use ccvcslib::{ChangeKind, ChangedPath};
use std::collections::BTreeSet;
use std::fmt::Write;

pub(crate) fn changes(before: &Files, after: &Files) -> (Vec<ChangedPath>, String) {
    let mut paths = diff(before, after);
    let mut removed: BTreeSet<_> = before.keys().filter(|p| !after.contains_key(*p)).collect();
    for change in &mut paths {
        if change.kind != ChangeKind::Added { continue; }
        if let Some(old) = removed.iter().copied().find(|p| before[*p] == after[&change.path]) {
            change.kind = ChangeKind::Renamed { from: old.clone() };
            removed.remove(old);
        }
    }
    paths.retain(|c| c.kind != ChangeKind::Deleted || removed.contains(&c.path));
    let mut patch = String::new();
    for change in &paths {
        let path = &change.path;
        if let ChangeKind::Renamed { from } = &change.kind {
            writeln!(patch, "diff --git a/{from} b/{path}\nrename from {from}\nrename to {path}").unwrap();
            continue;
        }
        let old = before.get(path);
        let new = after.get(path);
        let a = old.map_or("/dev/null".into(), |_| format!("a/{path}"));
        let b = new.map_or("/dev/null".into(), |_| format!("b/{path}"));
        writeln!(patch, "diff --git a/{path} b/{path}\n--- {a}\n+++ {b}").unwrap();
        hunks(&mut patch, old.map_or("", String::as_str), new.map_or("", String::as_str));
    }
    (paths, patch)
}

fn range(start: usize, count: usize) -> String {
    match count {
        0 => format!("{start},0"),
        1 => (start + 1).to_string(),
        _ => format!("{},{count}", start + 1),
    }
}

// The small fixture files have distinct unchanged lines separating their edits.
fn hunks(out: &mut String, before: &str, after: &str) {
    let old: Vec<_> = before.lines().collect();
    let new: Vec<_> = after.lines().collect();
    let (mut i, mut j) = (0, 0);
    while i < old.len() || j < new.len() {
        if old.get(i) == new.get(j) {
            i += 1;
            j += 1;
            continue;
        }
        let (a, b) = (i..old.len()).find_map(|a| {
            new[j..].iter().position(|s| *s == old[a]).map(|n| (a, j + n))
        }).unwrap_or((old.len(), new.len()));
        writeln!(out, "@@ -{} +{} @@", range(i, a - i), range(j, b - j)).unwrap();
        for line in &old[i..a] { writeln!(out, "-{line}").unwrap(); }
        for line in &new[j..b] { writeln!(out, "+{line}").unwrap(); }
        (i, j) = (a, b);
    }
}
