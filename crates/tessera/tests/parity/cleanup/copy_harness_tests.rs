// codechi:test zit
use std::fs;

use crate::test_dir::TestDir;

use super::copy_harness::copy_harness;

#[test]
fn zit_copy_harness_copies_the_upstream_lock_byte_equal() {
    let root = TestDir::new("copy-harness-upstream");
    copy_harness(&root.path, &[]);

    for (name, source) in [
        (
            "package.json",
            concat!(env!("CARGO_MANIFEST_DIR"), "/tests/parity/upstream/package.json"),
        ),
        (
            "package-lock.json",
            concat!(env!("CARGO_MANIFEST_DIR"), "/tests/parity/upstream/package-lock.json"),
        ),
    ] {
        let copied = root.path.join("crates/tessera/tests/parity/upstream").join(name);
        assert!(copied.is_file(), "missing copied file: {}", copied.display());
        assert_eq!(fs::read(&copied).unwrap(), fs::read(source).unwrap(), "{name}");
    }
}
