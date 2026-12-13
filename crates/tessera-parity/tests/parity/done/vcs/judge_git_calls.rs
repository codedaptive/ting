//! Judges the git trace for Done 9 (b): ccting's git child processes all come from ccvcslib, and none writes.
use std::collections::BTreeMap;

use super::{attribute_git_call, owning_lane, site_scope, Attribution, GitCall, Scope, Site, SiteKind};
use crate::done::Assertion;

/// A write's failure label, owners and site: judged under server spec rule 19, owned by ccvcslib's two callers'
/// lanes at the lines that depend on it.
const WRITE: (&str, &[&str], &str) =
    ("a write: server spec rule 19", &["sync", "server"], "crates/vcs/Cargo.toml:8, crates/server-host/Cargo.toml:10");

/// An unattributed call's failure label, owners and site: it has no known owner.
const UNATTRIBUTED: (&str, &[&str], &str) =
    ("unattributed: not a ccvcslib read, a write or a scanned crates/vcs call", &["unknown"], "unknown");

/// One kind of call outside ccvcslib: its failure line's label, its owners and its site.
struct Outside {
    label: &'static str,
    owners: Vec<String>,
    site: String,
}

impl Outside {
    fn of((label, owners, site): (&'static str, &[&str], &str)) -> Self {
        Outside { label, owners: owners.iter().map(|o| o.to_string()).collect(), site: site.to_string() }
    }
}

/// Assertions 9b1 and 9b2 over `calls`, counting only calls with "ccting" in their ancestor chain (the script's own
/// git calls are not ccting's). 9b1 passes when at least one was seen: with none, the shim saw nothing and the
/// process check proves nothing. 9b2 passes when every one is a ccvcslib read. crates/vcs's git spawns are the
/// production Spawn sites under crates/vcs/ in `sites` (9a's source scan); a call is traced to crates/vcs only while
/// there is one, and that row's owners are the spawns' lanes and its site the spawns. 9b2's evidence groups the
/// ccvcslib calls by subcommand with counts (by design), says that a crate's own spawn with a ccvcslib subcommand
/// reads as ccvcslib here (9a judges the callers), names the crates/vcs spawns, then gives each other call as
/// `git <args> (<label>)`. Its owner is the distinct owners of the outside calls found, its site the first found's,
/// in the order crates/vcs, write, unattributed.
pub fn judge_git_calls(calls: &[GitCall], sites: &[Site]) -> Vec<Assertion> {
    let ccting: Vec<&GitCall> = calls.iter().filter(|call| call.chain.iter().any(|name| name == "ccting")).collect();
    let seen = Assertion {
        id: "9b1".into(),
        pass: !ccting.is_empty(),
        evidence: format!("{} git calls from ccting seen by the shim", ccting.len()),
        owner: "parity".into(),
        site: "crates/tessera-parity/tests/parity/bin/done-9.sh:1".into(),
    };
    let outside = [crates_vcs(sites), Outside::of(WRITE), Outside::of(UNATTRIBUTED)];
    let mut by_subcommand: BTreeMap<String, usize> = BTreeMap::new();
    let mut failures = Vec::new();
    let mut found = [false; 3];
    for call in &ccting {
        let kind = match attribute_git_call(&call.args, !outside[0].site.is_empty()) {
            Attribution::Ccvcslib(name) => {
                *by_subcommand.entry(name).or_default() += 1;
                continue;
            }
            Attribution::CratesVcs => 0,
            Attribution::Write(_) => 1,
            Attribution::Unattributed => 2,
        };
        found[kind] = true;
        failures.push(format!("git {} ({})", call.args.join(" "), outside[kind].label));
    }
    let counts: Vec<String> = by_subcommand.iter().map(|(name, n)| format!("{name} {n}")).collect();
    let mut evidence = format!(
        "ccvcslib calls by subcommand (by design: ccvcslib spawns git, at v0.6.8, the tag Cargo.toml's ccvcslib line \
         pins): {}; callers are judged by 9a alone: a crate's own git spawn with a ccvcslib subcommand reads as ccvcslib here; \
         crates/vcs git spawns in the source: {}",
        if counts.is_empty() { "none".to_string() } else { counts.join(", ") },
        if outside[0].site.is_empty() { "none, so no call is traced to crates/vcs" } else { &outside[0].site }
    );
    if !failures.is_empty() {
        evidence.push_str(&format!("; {} calls outside ccvcslib: {}", failures.len(), failures.join("; ")));
    }
    let present: Vec<&Outside> = outside.iter().zip(found).filter(|(_, found)| *found).map(|(o, _)| o).collect();
    let owners = distinct(present.iter().flat_map(|o| o.owners.iter().cloned()));
    let site = present.first().map_or(String::new(), |o| o.site.clone());
    let only_ccvcslib =
        Assertion { id: "9b2".into(), pass: failures.is_empty(), evidence, owner: owners.join(", "), site };
    vec![seen, only_ccvcslib]
}

/// The crates/vcs row: crates/vcs's git spawns are the production Spawn sites under crates/vcs/ in `sites`, as
/// `path:line` joined ", " for the site, their distinct lanes for the owners; both empty when there is none.
fn crates_vcs(sites: &[Site]) -> Outside {
    let spawns: Vec<&Site> = sites
        .iter()
        .filter(|s| {
            s.path.starts_with("crates/vcs/") && site_scope(&s.path) == Scope::Production && s.kind == SiteKind::Spawn
        })
        .collect();
    Outside {
        label: "crates/vcs",
        owners: distinct(spawns.iter().map(|s| owning_lane(&s.path))),
        site: spawns.iter().map(|s| format!("{}:{}", s.path, s.line)).collect::<Vec<_>>().join(", "),
    }
}

/// `items` without repeats, in first-seen order.
fn distinct(items: impl Iterator<Item = String>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for item in items {
        if !out.contains(&item) {
            out.push(item);
        }
    }
    out
}
