use std::path::PathBuf;

pub(super) fn clock(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/parity/cleanup/fixtures")
        .join(name)
}
