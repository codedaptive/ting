use ::server_core::protocol::{LayerState, QueuePlace};

pub(super) fn queued_layer_state(place: Option<&QueuePlace>, ensuring: bool) -> Option<LayerState> {
    match place {
        Some(QueuePlace::Queued { .. }) => Some(LayerState::Queued),
        Some(QueuePlace::Running) => Some(LayerState::Running),
        Some(QueuePlace::NotQueued) | None => ensuring.then_some(LayerState::Queued),
        Some(QueuePlace::OlderFormat) => None,
    }
}
