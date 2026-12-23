// codechi:test zit
use super::queue_test_support::open_queue;
use super::{JobKind, Lane, Runner};
use crate::registry::{register_project, ProjectKind, RegisterOptions};

#[test]
fn registered_repo_is_cached_but_layer_is_read_per_job() {
    let (dir, _, mut queue) = open_queue("runner-for");
    let root = dir.join("root");
    std::fs::create_dir(&root).unwrap();
    let mut opts = RegisterOptions { common_dir: Some("/repo".into()), ..Default::default() };
    register_project(&dir, &root, &opts).unwrap();
    let id = queue.enqueue(JobKind::ColdBuild, root.to_str().unwrap(), None, &[]).unwrap();
    let jobs = queue.unclassified();
    queue.record_runners(super::classify_jobs(&dir, jobs));
    assert_eq!((queue.runners[&id].clone(), queue.bases.get(&id).cloned()), (Runner { repo: "/repo".into(), lane: Lane::Base, root: root.to_str().unwrap().into(), folder: None }, None));
    opts.common_dir = Some("/changed".into());
    opts.base = Some("/base".into());
    opts.kind = Some(ProjectKind::Index);
    register_project(&dir, &root, &opts).unwrap();
    for folder in [None, Some("custom")] {
        assert_eq!(super::runner_for::runner_for(&dir, root.to_str().unwrap(), folder, queue.repo_of(root.to_str().unwrap()).map(str::to_owned)), (Runner { repo: "/repo".into(), lane: Lane::Overlay, root: root.to_str().unwrap().into(), folder: folder.map(str::to_owned) }, Some("/base".into())), "folder={folder:?}");
    }
}

use super::lane_of::lane_of;

#[test]
fn layer_record_selects_the_lane() {
    for (layered, expected) in [(false, Lane::Base), (true, Lane::Overlay)] {
        assert_eq!(lane_of(layered), expected, "layered={layered}");
    }
}
