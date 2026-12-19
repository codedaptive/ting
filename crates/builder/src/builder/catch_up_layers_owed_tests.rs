// codechi:test zut
use super::catch_up_layers_owed::catch_up_layers_owed;
use super::finish_action::FinishRoute::{Cancelled, Deadline, Requeue, Settle};

#[test]
fn catch_up_layers_owed_only_on_successful_settlement() {
    for (name, route, ok, expected) in [
        ("deadline ok", Deadline, true, false),
        ("deadline error", Deadline, false, false),
        ("cancelled ok", Cancelled, true, false),
        ("cancelled error", Cancelled, false, false),
        ("requeue ok", Requeue, true, false),
        ("requeue error", Requeue, false, false),
        ("settle ok", Settle, true, true),
        ("settle error", Settle, false, false),
    ] {
        assert_eq!(catch_up_layers_owed(&route, ok), expected, "{name}");
    }
}
