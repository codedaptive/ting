// codechi:test zit

use std::path::Path;
use std::sync::Arc;

use ::builder::registry::{register_project_over, ProjectKind, RegisterOptions};
use ::builder::{BuilderQueue, JobKind, Lane, Runner, SystemClock};
use ::repo_state::GitVcs;

use crate::support::{git, temp_tree, write};

#[test]
fn zit_asked_layer_carries_earlier_root_and_base_jobs() {
    let tree = temp_tree("asked-layer-dependencies");
    let base = tree.root.join("base");
    let sibling = tree.root.join("sibling");
    let layer = tree.root.join("layer");
    let state = tree.root.join("state");
    write(&base, "file.rs", "pub fn fixture() {}\n");
    git(&base, &["init", "-q"]);
    git(&base, &["add", "."]);
    git(&base, &["commit", "-q", "-m", "fixture"]);
    for root in [&sibling, &layer] {
        git(&base, &["worktree", "add", "-q", "--detach", root.to_str().unwrap(), "HEAD"]);
        register_project_over(&state, root, &RegisterOptions {
            base: Some(base.to_str().unwrap().into()),
            kind: Some(ProjectKind::Overlay),
            ..Default::default()
        }, &GitVcs::default()).unwrap();
    }
    let mut queue = BuilderQueue::open(&state, Arc::new(SystemClock)).unwrap();
    for (kind, root) in [
        (JobKind::Open, &sibling),
        (JobKind::ColdBuild, &base),
        (JobKind::CatchUp, &base),
        (JobKind::CatchUp, &layer),
        (JobKind::Open, &layer),
        (JobKind::Sync, &layer),
    ] {
        queue.enqueue(kind, root.to_str().unwrap(), None, &[]).unwrap();
    }
    assert!(queue.lease(&Runner { repo: "unrelated".into(), lane: Lane::Overlay }).is_none());
    queue.ask(layer.to_str().unwrap(), None);
    let order: Vec<_> = queue.state().waiting.iter().map(|job| {
        (Path::new(&job.root).file_name().unwrap().to_str().unwrap().to_owned(), job.kind)
    }).collect();
    assert_eq!(order, [
        ("base".into(), JobKind::ColdBuild),
        ("base".into(), JobKind::CatchUp),
        ("layer".into(), JobKind::CatchUp),
        ("layer".into(), JobKind::Open),
        ("layer".into(), JobKind::Sync),
        ("sibling".into(), JobKind::Open),
    ]);
}
