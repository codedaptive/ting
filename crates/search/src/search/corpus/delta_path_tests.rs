// codechi:test zut
use std::path::Path;

use super::delta_path::delta_path;

#[test]
fn the_delta_sits_beside_the_sidecar() {
    let sidecar = Path::new("/data/ccting-search.db");
    assert_eq!(
        delta_path(sidecar),
        Path::new("/data/ccting-search-delta.db")
    );
}
