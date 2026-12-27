use std::path::Path;

use super::copy_dir::copy_dir;

pub fn copy_lineage(root: &Path) {
    copy_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/parity/scenarios/lineage"),
        &root.join("crates/tessera/tests/parity/scenarios/lineage"),
    );
}
