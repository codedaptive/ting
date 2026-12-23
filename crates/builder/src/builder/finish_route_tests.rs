// codechi:test zut
use super::finish_action::FinishRoute::*;
use super::finish_route::finish_route;
use crate::JobKind::{Open, Sync};

#[test]
fn deadline_precedes_requeue() {
    for (stopped, moving, kind, expected) in [
        (true, true, Sync, Deadline),
        (true, false, Sync, Deadline),
        (true, true, Sync, Deadline),
        (false, true, Sync, Requeue),
        (false, true, Open, Settle),
        (false, false, Sync, Settle),
    ] {
        assert_eq!(finish_route(stopped, moving, kind), expected, "{kind:?} {stopped} {moving}");
    }
}
