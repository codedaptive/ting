// codechi:test zut
use super::queued_layer_state::queued_layer_state;
use ::server_core::protocol::{LayerState, QueuePlace};

#[test]
fn zut_queued_layer_state() {
    let queued = Some(QueuePlace::Queued { jobs_ahead: 2, cold_builds_ahead: 1 });
    for (place, ensuring, expected) in [
        (queued.clone(), false, Some(LayerState::Queued)),
        (queued, true, Some(LayerState::Queued)),
        (Some(QueuePlace::Running), false, Some(LayerState::Running)),
        (Some(QueuePlace::Running), true, Some(LayerState::Running)),
        (Some(QueuePlace::NotQueued), false, None),
        (Some(QueuePlace::NotQueued), true, Some(LayerState::Queued)),
        (Some(QueuePlace::OlderFormat), false, None),
        (Some(QueuePlace::OlderFormat), true, None),
        (None, false, None),
        (None, true, Some(LayerState::Queued)),
    ] {
        assert_eq!(queued_layer_state(place.as_ref(), ensuring), expected, "{place:?} {ensuring}");
    }
}
