// codechi:test rit
//! Tests of `stamp_seed_nonce`: a missing file is refused, not created.

use repo_state::git::temp_dir;
use super::stamp_seed_nonce;

#[test]
fn s124_stamp_missing_file_errors_without_creating_it() {
    let root = temp_dir("nonce-missing");
    let path = root.join("missing.db");
    assert!(stamp_seed_nonce(&path).is_err());
    assert!(!path.exists());
}
