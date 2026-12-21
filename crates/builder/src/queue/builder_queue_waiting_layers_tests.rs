// codechi:test zit
use super::queue_test_support::open_queue;
use super::{JobKind, Lane, Runner};

#[test]
fn waiting_layers_selects_layer_builds_and_deferred_jobs_with_a_base() {
    let runner = Runner { repo: "/repo".into(), lane: Lane::Overlay, root: "/layer".into(), folder: Some("alt".into()) };
    for (kind, base, deferred, expected) in [
        (JobKind::Open, Some("/base"), false, true),
        (JobKind::ColdBuild, Some("/base"), false, true),
        (JobKind::ColdBuild, None, false, false),
        (JobKind::CatchUp, Some("/base"), false, false),
        (JobKind::CatchUp, Some("/base"), true, true),
    ] {
        let (_dir, _, mut queue) = open_queue("waiting-layers");
        let id = queue.enqueue(kind, "/layer", Some("alt"), &[]).unwrap();
        queue.record_runners(vec![(id, "/layer".into(), runner.clone(), base.map(String::from))]);
        let layer = ("/layer".into(), "/base".into(), Some("alt".into()));
        assert_eq!(
            queue.waiting_layers(&runner, |_| deferred),
            if expected { vec![layer] } else { vec![] },
            "{kind:?} {base:?} deferred={deferred}"
        );
    }
}
