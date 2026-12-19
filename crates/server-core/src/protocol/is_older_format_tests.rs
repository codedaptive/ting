// codechi:test zut
use super::is_older_format::is_older_format;
use super::{LayerState, QueuePlace};

#[test]
fn is_older_format_reads_the_layer_on_an_overlay_and_the_queue_place_on_a_plain_index() {
    let queued = QueuePlace::Queued { jobs_ahead: 2, cold_builds_ahead: 0 };
    for (case, layer, place, expected) in [
        ("plain index, older format", None, Some(QueuePlace::OlderFormat), true),
        ("plain index, queued sync", None, Some(queued.clone()), false),
        ("plain index, not queued", None, Some(QueuePlace::NotQueued), false),
        ("plain index, no builder", None, None, false),
        ("overlay layer, older format", Some(LayerState::OlderFormat), None, true),
        ("overlay layer, older format, base queued", Some(LayerState::OlderFormat), Some(queued.clone()), true),
        ("overlay layer, rebuild queued", Some(LayerState::Queued), Some(QueuePlace::OlderFormat), false),
        ("overlay layer, built", Some(LayerState::Built), None, false),
    ] {
        assert_eq!(is_older_format(layer.as_ref(), place.as_ref()), expected, "{case}");
    }
}
