// codechi:test zut
use super::layer_path;
use std::path::{Path, PathBuf};

#[test]
fn zut_layer_path_sits_in_project_layers_named_as_the_record() {
    assert_eq!(
        layer_path(Path::new("/state"), "/x/r"),
        PathBuf::from("/state/project-layers/883b700e7bc1944d.json")
    );
}
