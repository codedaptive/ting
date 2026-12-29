use std::rc::Rc;

use super::ready_to_publish;

#[test]
fn preparation_rechecks_depth_before_publication() {
    for (depth, expected, discard) in [(Some(9), None, true), (None, Some("graph"), false)] {
        let graph = Rc::<str>::from("graph");
        let open = Rc::downgrade(&graph);
        let mut discarded = false;
        let ready = ready_to_publish(
            Ok(graph),
            || depth,
            || {
                assert!(open.upgrade().is_none());
                discarded = true;
            },
        )
        .unwrap();
        assert_eq!((ready.as_deref(), discarded), (expected, discard), "{depth:?}");
    }
}
