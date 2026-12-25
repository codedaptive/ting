// codechi:test zit
use super::queue_test_support::open_queue;
use super::{JobKind, Lane, Runner};

#[test]
fn waiting_layers_selects_layer_builds_with_or_without_a_base() {
    for (lane, kind, base, expected) in [
        (Lane::Overlay, JobKind::Open, Some("/base"), true),
        (Lane::Overlay, JobKind::ColdBuild, Some("/base"), true),
        (Lane::Overlay, JobKind::Open, None, true),
        (Lane::Overlay, JobKind::ColdBuild, None, true),
        (Lane::Base, JobKind::ColdBuild, None, false),
        (Lane::Overlay, JobKind::CatchUp, Some("/base"), false),
    ] {
        let runner = Runner { repo: "/repo".into(), lane, root: "/layer".into(), folder: Some("alt".into()) };
        let (_dir, _, mut queue) = open_queue("waiting-layers");
        let id = queue.enqueue(kind, "/layer", Some("alt"), &[]).unwrap();
        queue.record_runners(vec![(id, "/layer".into(), runner.clone(), base.map(String::from))]);
        let layer = ("/layer".into(), base.map(String::from), Some("alt".into()));
        assert_eq!(
            queue.waiting_layers(&runner),
            if expected { vec![layer] } else { vec![] },
            "{runner:?} {kind:?} {base:?}"
        );
    }
}
