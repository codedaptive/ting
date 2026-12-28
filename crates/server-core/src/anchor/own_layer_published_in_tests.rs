use super::{own_layer_published_in, status_fixture::state};
use std::path::Path;

#[test]
fn own_layer_published_in_requires_the_current_published_generation_at_that_key() {
    let mut state = state();
    for (root, folder, current, expected) in [
        ("repo", ".data", Some(7), true),
        ("repo", ".data", Some(8), false),
        ("repo", ".data", None, false),
        ("repo", ".other", Some(7), false),
        ("other", ".data", Some(7), false),
    ] {
        state.own_layers[0].current_generation = current;
        assert_eq!(own_layer_published_in(&state, Path::new(root), Some(folder)), expected, "{root}/{folder} {current:?}");
    }
}
