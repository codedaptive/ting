// codechi:test zit
use ::index::{sync_paths, IndexOptions, IndexPhase, NoSearchSink};
use ::repo_state::GitVcs;
use ::watcher::ChangeSet;

use super::cargo_workspace_fixture::{pending, targets, Workspace, ROOT};
use super::support::write;

fn exercise(
    name: &str,
    edits: &[(&str, Option<&str>)],
    reached: &str,
    reached_name: &str,
    before: (&str, &str),
    after: &[(String, String)],
    at_resolving: impl Fn(&::store::Store),
) {
    let fixture = Workspace::new(name);
    let root = fixture.root();
    let store = &fixture.store;
    assert_eq!(
        targets(store, reached, reached_name),
        [(before.0.into(), before.1.into())]
    );
    assert_eq!(
        targets(store, "other/src/lib.rs", "independent"),
        [("beta/src/lib.rs".into(), "independent".into())]
    );
    for (path, value) in edits {
        match value {
            Some(value) => write(&root, path, value),
            None => std::fs::remove_file(root.join(path)).unwrap(),
        }
    }
    let vcs = GitVcs::default();
    let options = IndexOptions {
        git: Some(&vcs),
        ..IndexOptions::default()
    };
    let changes = ChangeSet {
        changed: edits
            .iter()
            .filter_map(|(path, value)| value.map(|_| (*path).into()))
            .collect(),
        removed: edits
            .iter()
            .filter_map(|(path, value)| value.is_none().then(|| (*path).into()))
            .collect(),
        ..ChangeSet::default()
    };
    let mut observed = None;
    let result = sync_paths(
        &root,
        store,
        &changes,
        &options,
        None,
        &mut NoSearchSink,
        &mut |progress| {
            if progress.phase == IndexPhase::Resolving && observed.is_none() {
                at_resolving(store);
                observed = Some((
                    targets(store, "other/src/lib.rs", "independent"),
                    pending(store, "other/src/lib.rs", "independent"),
                    targets(store, reached, reached_name),
                    pending(store, reached, reached_name),
                ));
            }
        },
        None,
    )
    .unwrap();
    assert!(result.success);
    let (unreached_targets, unreached_pending, reached_targets, reached_pending) =
        observed.expect("resolution progress must fire");
    assert_eq!(
        unreached_targets,
        [("beta/src/lib.rs".into(), "independent".into())]
    );
    assert!(!unreached_pending);
    assert!(reached_targets.is_empty());
    assert!(reached_pending);
    assert_eq!(targets(store, reached, reached_name), after);
    assert_eq!(
        targets(store, "other/src/lib.rs", "independent"),
        [("beta/src/lib.rs".into(), "independent".into())]
    );
}

#[test]
fn manifest_outside_closure_keeps_binding() {
    exercise(
        "manifest-outside",
        &[(
            "alpha/Cargo.toml",
            Some("[package]\nname = \"alpha\"\nversion = \"0.1.0\"\n[dependencies]\nbeta = { path = \"../beta\" }\n"),
        )],
        "app/src/lib.rs",
        "local",
        ("app/src/lib.rs", "local"),
        &[("app/src/lib.rs".into(), "local".into())],
        |_| {},
    );
}

#[test]
fn manifest_repoint_rebinds_dependent() {
    exercise(
        "manifest-repoint",
        &[(
            "app/Cargo.toml",
            Some("[package]\nname = \"app\"\nversion = \"0.1.0\"\n[dependencies]\nalpha = { package = \"beta\", path = \"../beta\" }\n"),
        )],
        "app/src/lib.rs",
        "helper",
        ("alpha/src/lib.rs", "helper"),
        &[("beta/src/lib.rs".into(), "helper".into())],
        |_| {},
    );
}

#[test]
fn removed_manifest_reopens_old_dependents() {
    exercise(
        "manifest-removed",
        &[("alpha/Cargo.toml", None)],
        "app/src/lib.rs",
        "helper",
        ("alpha/src/lib.rs", "helper"),
        &[],
        |_| {},
    );
}

#[test]
fn workspace_dependency_reopens_only_inheritors() {
    let changed = ROOT.replace(
        "alpha = { path = \"alpha\" }",
        "alpha = { package = \"beta\", path = \"beta\" }",
    );
    exercise(
        "workspace-dependency",
        &[("Cargo.toml", Some(&changed))],
        "inherited/src/lib.rs",
        "helper",
        ("alpha/src/lib.rs", "helper"),
        &[("beta/src/lib.rs".into(), "helper".into())],
        |store| {
            assert!(!pending(store, "app/src/lib.rs", "helper"));
            assert_eq!(
                targets(store, "app/src/lib.rs", "helper"),
                [("alpha/src/lib.rs".into(), "helper".into())]
            );
        },
    );
}
