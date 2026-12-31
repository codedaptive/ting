// codechi:test zut
use super::queued_layer_state::queued_layer_state;
use ::server_core::protocol::{LayerState, QueuePlace};

#[test]
fn zut_queued_layer_state() {
    for (place, expected) in [
        (Some(QueuePlace::Queued { jobs_ahead: 2, cold_builds_ahead: 1 }), Some(LayerState::Queued)),
        (Some(QueuePlace::Running), Some(LayerState::Running)),
        (Some(QueuePlace::NotQueued), None),
        (Some(QueuePlace::OlderFormat), None),
        (None, None),
    ] {
        assert_eq!(queued_layer_state(place.as_ref()), expected, "{place:?}");
    }
}
