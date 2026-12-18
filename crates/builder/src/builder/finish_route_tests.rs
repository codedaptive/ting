// codechi:test zut
use super::finish_action::FinishRoute::*;
use super::finish_route::finish_route;
use crate::JobKind::{Open, Sync};

#[test]
fn deadline_precedes_cancel_and_requeue() {
    for (stopped, cancelled, moving, kind, expected) in [
        (true, false, true, Sync, Deadline),
        (true, true, false, Sync, Deadline),
        (true, true, true, Sync, Deadline),
        (false, true, true, Sync, Cancelled),
        (false, false, true, Sync, Requeue),
        (false, false, true, Open, Settle),
        (false, false, false, Sync, Settle),
    ] {
        assert_eq!(finish_route(stopped, cancelled, moving, kind), expected, "{kind:?} {stopped} {cancelled} {moving}");
    }
}
