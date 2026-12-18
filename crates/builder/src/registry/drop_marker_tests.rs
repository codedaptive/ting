// codechi:test zut
use std::path::Path;

#[test]
fn drop_marker_is_beside_the_layer() {
    assert_eq!(
        super::drop_marker(Path::new("/state"), Path::new("/x/r")),
        Path::new("/state/project-layers/883b700e7bc1944d.drop-index")
    );
}
