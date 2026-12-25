// codechi:test zit
use super::queue_test_support::open_queue;
use super::{JobKind, Lane, Runner};

#[test]
fn waiting_layers_selects_a_layered_runners_builds() {
    for (lane, kind, expected) in [
        (Lane::Overlay, JobKind::Open, true),
        (Lane::Overlay, JobKind::ColdBuild, true),
        (Lane::Base, JobKind::ColdBuild, false),
        (Lane::Overlay, JobKind::CatchUp, false),
    ] {
        let runner = Runner { repo: "/repo".into(), lane, root: "/layer".into(), folder: Some("alt".into()) };
        let (_dir, _, mut queue) = open_queue("waiting-layers");
        let id = queue.enqueue(kind, "/layer", Some("alt"), &[]).unwrap();
        queue.record_runners(vec![(id, "/layer".into(), runner.clone())]);
        let layer = ("/layer".into(), Some("alt".into()));
        assert_eq!(queue.waiting_layers(&runner), if expected { vec![layer] } else { vec![] }, "{runner:?} {kind:?}");
    }
}
