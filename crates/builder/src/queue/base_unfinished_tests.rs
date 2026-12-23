// codechi:test zit
use super::queue_test_support::open_queue;
use super::{JobKind, Lane, Runner};
use crate::registry::{register_project, ProjectKind, RegisterOptions};

#[test]
fn a_layer_waits_for_a_finished_base_in_its_own_folder() {
    let (dir, _, mut queue) = open_queue("base-seed");
    let layer = dir.join("layer");
    std::fs::create_dir(&layer).unwrap();
    let root = dir.join("base");
    std::fs::create_dir(&root).unwrap();
    std::fs::write(root.join("lib.rs"), "pub fn base() {}\n").unwrap();
    let base = root.to_string_lossy().into_owned();
    let opts = RegisterOptions {
        common_dir: Some("/repo".into()),
        base: Some(base.clone()),
        kind: Some(ProjectKind::Overlay),
        ..Default::default()
    };
    register_project(&dir, &layer, &opts).unwrap();
    let layer = layer.to_str().unwrap();
    let runner = Runner { repo: "/repo".into(), lane: Lane::Overlay, root: layer.into(), folder: None };
    let seed = queue.enqueue(JobKind::Seed, &base, None, &[]).unwrap();
    let blocked = queue.enqueue(JobKind::Open, layer, None, &[]).unwrap();
    queue.enqueue(JobKind::Open, layer, Some("alt"), &[]).unwrap();
    assert!(queue.lease(&runner).is_none());
    assert_eq!(queue.lease_next().unwrap().id, seed);
    assert!(queue.lease(&runner).is_none());
    queue.complete(&seed).unwrap();
    assert!(queue.lease(&runner).is_none());
    let store = ::store::Store::open_writer(&::store::location::database_path(&root)).unwrap();
    ::index::index_repo(&root, &store, &::index::IndexOptions::default(), &mut ::index::NoSearchSink, &mut |_| {}, None)
        .unwrap();
    store.close().unwrap();
    assert_eq!(queue.lease(&runner).unwrap().id, blocked);
    queue.complete(&blocked).unwrap();
    let alt = Runner { folder: Some("alt".into()), ..runner };
    assert!(queue.lease(&alt).is_none());
}
