use super::{LayerState, QueuePlace};

pub fn is_older_format(layer: Option<&LayerState>, place: Option<&QueuePlace>) -> bool {
    matches!(layer, Some(LayerState::OlderFormat)) || (layer.is_none() && matches!(place, Some(QueuePlace::OlderFormat)))
}
