use std::path::{Path, PathBuf};

pub(super) fn adapter() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/parity/tool/tool.sh")
}
