// codechi:test zit
use super::queue_test_support::open_queue;
use super::{JobKind, Lane, Runner};
use crate::registry::{register_project, ProjectKind, RegisterOptions};

#[test]
fn a_layer_waits_for_a_seed_of_its_base_only_in_the_same_folder() {
    let (dir, _, mut queue) = open_queue("base-seed");
    let layer = dir.join("layer");
    std::fs::create_dir(&layer).unwrap();
    let base = dir.join("base").to_string_lossy().into_owned();
    let opts = RegisterOptions {
        common_dir: Some("/repo".into()),
        base: Some(base.clone()),
        kind: Some(ProjectKind::Overlay),
        ..Default::default()
    };
    register_project(&dir, &layer, &opts).unwrap();
    let layer = layer.to_str().unwrap();
    let runner = Runner { repo: "/repo".into(), lane: Lane::Overlay };
    let seed = queue.enqueue(JobKind::Seed, &base, None, &[]).unwrap();
    let blocked = queue.enqueue(JobKind::Open, layer, None, &[]).unwrap();
    let other = queue.enqueue(JobKind::Open, layer, Some("alt"), &[]).unwrap();
    assert_eq!(queue.lease(&runner).unwrap().id, other);
    queue.complete(&other).unwrap();
    assert!(queue.lease(&runner).is_none());
    assert_eq!(queue.lease_next().unwrap().id, seed);
    assert!(queue.lease(&runner).is_none());
    queue.complete(&seed).unwrap();
    assert_eq!(queue.lease(&runner).unwrap().id, blocked);
}
