// codechi:test zut
use std::path::Path;

use super::base_path::base_path;

#[test]
fn each_generation_has_its_own_base_file() {
    let sidecar = Path::new("/data/ccting-search.db");
    assert_eq!(
        base_path(sidecar, 1),
        Path::new("/data/ccting-search-base-1.db")
    );
    assert_eq!(
        base_path(sidecar, 12),
        Path::new("/data/ccting-search-base-12.db")
    );
}
