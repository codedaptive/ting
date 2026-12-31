// codechi:test zit
use super::queue_test_support::open_queue;
use super::{JobKind, Lane, Runner};
use crate::registry::{child_branch, register_project, RegisterOptions};

#[test]
fn registered_repo_is_cached_but_lineage_is_read_per_job() {
    let (dir, _, mut queue) = open_queue("runner-for");
    let root = dir.join("root");
    std::fs::create_dir(&root).unwrap();
    let name = root.to_str().unwrap();
    let mut opts = RegisterOptions { common_dir: Some("/repo".into()), ..Default::default() };
    register_project(&dir, &root, &opts).unwrap();
    let id = queue.enqueue(JobKind::ColdBuild, name, None, &[]).unwrap();
    let jobs = queue.unclassified();
    queue.record_runners(super::classify_jobs(&dir, jobs));
    assert_eq!(queue.runners[&id], Runner { repo: "/repo".into(), lane: Lane::Base, root: name.into(), folder: None });
    opts.common_dir = Some("/changed".into());
    register_project(&dir, &root, &opts).unwrap();
    child_branch(&root);
    for folder in [None, Some("custom")] {
        assert_eq!(
            super::runner_for::runner_for(&dir, name, folder, queue.repo_of(name).map(str::to_owned)),
            Runner { repo: "/repo".into(), lane: Lane::Overlay, root: name.into(), folder: folder.map(str::to_owned) },
            "folder={folder:?}"
        );
    }
}

use super::lane_of::lane_of;

#[test]
fn a_layered_folder_selects_the_lane() {
    for (layered, expected) in [(false, Lane::Base), (true, Lane::Overlay)] {
        assert_eq!(lane_of(layered), expected, "layered={layered}");
    }
}
