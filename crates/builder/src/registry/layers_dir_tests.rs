// codechi:test zut
use super::layers_dir;
use std::path::Path;

#[test]
fn layers_dir_under_state_dir() {
    for (name, state, expected) in [("state folder", "/s", "/s/project-layers")] {
        assert_eq!(layers_dir(Path::new(state)), Path::new(expected), "{name}");
    }
}
