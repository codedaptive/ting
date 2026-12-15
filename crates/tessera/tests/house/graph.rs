//! Read declarations, including optional, renamed, build and platform-specific dependencies.
use super::policy::{permits, PROGRAMS};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::Command;

type Links<'a> = BTreeMap<&'a str, BTreeSet<&'a str>>;

pub(super) fn metadata() -> Value {
    let output = Command::new(env!("CARGO"))
        .args(["metadata", "--format-version=1", "--no-deps", "--offline", "--locked"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output().expect("run cargo metadata");
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    serde_json::from_slice(&output.stdout).unwrap()
}

fn name(p: &Value) -> &str {
    p["name"].as_str().unwrap()
}

fn kind(p: &Value) -> &str {
    let k = p["metadata"]["ting"]["kind"].as_str().unwrap_or("");
    assert!(matches!(k, "data" | "pure" | "interface" | "logic" | "implementation" | "program"),
        "{} has missing or invalid package.metadata.ting.kind {k:?}", name(p));
    assert_eq!(k == "program", PROGRAMS.contains(&name(p)), "unexpected program kind for {}", name(p));
    k
}

// Only the test root builds dev dependencies. Its dependencies build their normal and build edges.
fn depth<'a>(n: &'a str, links: &Links<'a>, memo: &mut BTreeMap<&'a str, usize>) -> usize {
    if let Some(&known) = memo.get(n) {
        return known;
    }
    let d = links[n].iter().map(|next| 1 + depth(next, links, memo)).max().unwrap_or(0);
    memo.insert(n, d);
    d
}

pub(super) fn violations(meta: &Value) -> BTreeSet<String> {
    let packages = meta["packages"].as_array().unwrap();
    let by_path: BTreeMap<_, _> = packages.iter().map(|p| {
        (Path::new(p["manifest_path"].as_str().unwrap()).parent().unwrap(), p)
    }).collect();
    let mut issues = BTreeSet::new();
    let mut normal = Links::new();
    let mut tests = Links::new();
    for p in packages {
        let (owner, from) = (name(p), kind(p));
        let children = normal.entry(owner).or_default();
        let tested = p["targets"].as_array().unwrap().iter().any(|t| t["kind"][0] == "test");
        for dep in p["dependencies"].as_array().unwrap() {
            let Some(path) = dep["path"].as_str() else { continue };
            let Some(q) = by_path.get(Path::new(path)) else { continue };
            let (target, to) = (name(q), kind(q));
            let mode = dep["kind"].as_str().unwrap_or("normal");
            let dev = mode == "dev";
            let contracts = dep["features"].as_array().unwrap().iter().any(|f| f == "contracts");
            if !permits(owner, from, target, to, dev, contracts) {
                issues.insert(format!("{from} {owner} {mode} {to} {target}"));
            }
            if !dev {
                children.insert(target);
            }
            if tested && from != "program" {
                tests.entry(owner).or_default().insert(target);
            }
        }
    }
    let mut memo = BTreeMap::new();
    for (owner, targets) in tests {
        let d = targets.iter().map(|n| 1 + depth(n, &normal, &mut memo)).max().unwrap_or(0);
        if d > 3 {
            issues.insert(format!("depth {owner} {d}"));
        }
    }
    issues
}
