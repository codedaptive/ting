// codechi:test zit
//! The fingerprint is stable, and moves with every part of the map.

use super::workspace_fingerprint::workspace_fingerprint;
use super::workspace_packages::WorkspacePackages;
use super::PackageEntries;

fn base() -> WorkspacePackages {
    let mut ws = WorkspacePackages::default();
    ws.by_name.insert("a".into(), "packages/a".into());
    ws
}

#[test]
fn no_workspace_is_none_and_the_same_map_has_the_same_fingerprint() {
    assert_eq!(workspace_fingerprint(None), "none");
    let (one, two) = (
        workspace_fingerprint(Some(&base())),
        workspace_fingerprint(Some(&base())),
    );
    assert_eq!(one, two);
    assert_eq!(one.len(), 64);
    assert!(one.chars().all(|c| c.is_ascii_hexdigit()));
}

#[test]
fn every_part_of_the_map_changes_it() {
    let reference = workspace_fingerprint(Some(&base()));
    let mut by_name = base();
    by_name.by_name.insert("b".into(), "packages/b".into());
    let mut entry = base();
    entry
        .entry_by_name
        .insert("a".into(), "packages/a/Index.ets".into());
    let mut scoped = base();
    scoped.scoped_by_name.insert(
        "apps/x".into(),
        [("s".to_string(), "libs/s".to_string())].into(),
    );
    let mut entries = base();
    entries.entries_by_dir.insert(
        "packages/a".into(),
        PackageEntries {
            exports: None,
            main: Some(vec!["packages/a/m.js".into()]),
        },
    );
    let all: Vec<String> = [by_name, entry, scoped, entries]
        .iter()
        .map(|w| workspace_fingerprint(Some(w)))
        .collect();
    for (i, fp) in all.iter().enumerate() {
        assert_ne!(*fp, reference, "variant {i}");
        assert!(
            all.iter()
                .enumerate()
                .all(|(j, other)| i == j || other != fp),
            "variant {i} collides"
        );
    }
}
