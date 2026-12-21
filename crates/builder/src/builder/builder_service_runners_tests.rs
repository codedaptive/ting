// codechi:test zit
use super::builder_test_support::service;
use crate::{Lane, Runner};

#[test]
fn lists_live_runners_by_repo_lane_root_and_folder() {
    let (service, _recorded) = service("runner-list");
    let runner = |repo: &str, lane, root: &str, folder: Option<&str>| Runner {
        repo: repo.into(), lane, root: root.into(), folder: folder.map(str::to_owned),
    };
    let expected = [
        runner("/a", Lane::Base, "/z", None),
        runner("/a", Lane::Overlay, "/b", None),
        runner("/a", Lane::Overlay, "/b", Some("a")),
        runner("/a", Lane::Overlay, "/b", Some("z")),
        runner("/a", Lane::Overlay, "/c", None),
        runner("/z", Lane::Base, "/a", None),
    ];
    service.shared.lock().live_runners.extend(expected.iter().rev().cloned());
    assert_eq!(service.runners(), expected);
    assert!(!service.is_idle());
    service.shared.lock().live_runners.clear();
}
