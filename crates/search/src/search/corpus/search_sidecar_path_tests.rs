// codechi:test rit
use std::path::Path;

use super::search_sidecar_path;
use ::store::location::{DATABASE_FILENAME, DEFAULT_INDEX_DIR};

#[test]
fn the_sidecar_sits_beside_the_index() {
    let data_dir = Path::new("/data/project").join(DEFAULT_INDEX_DIR);
    assert_eq!(
        search_sidecar_path(&data_dir.join(DATABASE_FILENAME)),
        data_dir.join("ccting-search.db")
    );
}

#[test]
fn a_bare_file_name_gives_a_bare_sidecar_name() {
    assert_eq!(
        search_sidecar_path(Path::new(DATABASE_FILENAME)),
        Path::new("ccting-search.db")
    );
}
