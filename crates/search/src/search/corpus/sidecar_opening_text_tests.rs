// codechi:test zut
//! The error text for a sidecar file that failed to open.

use std::path::Path;

use super::sidecar_opening_text::sidecar_opening_text;

#[test]
fn zut_sidecar_opening_text_names_the_path_and_the_cause() {
    assert_eq!(
        sidecar_opening_text(Path::new("/tmp/tessera/sidecar.db"), "disk gone"),
        "search sidecar: opening /tmp/tessera/sidecar.db: disk gone"
    );
}
