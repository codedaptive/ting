use super::{status_fixture::state, status_stamp_of};
use std::path::Path;

#[test]
fn status_stamp_of_tracks_the_current_generation_and_state() {
    let mut state = state();
    for (current, expected) in [
        (None, None),
        (Some(7), Some("own:7:Published")),
        (Some(8), Some("own:8:Publishing")),
    ] {
        state.own_layers[0].current_generation = current;
        let snapshot = current.map(|_| &state);
        assert_eq!(
            status_stamp_of(snapshot, Path::new("repo"), Some(".data")).as_deref(),
            expected,
            "{current:?}"
        );
    }
}
