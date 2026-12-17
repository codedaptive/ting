// codechi:test zut
//! The error text for a sidecar path that is not UTF-8.

use std::path::Path;

use super::sidecar_not_utf8_text::sidecar_not_utf8_text;

#[test]
fn zut_sidecar_not_utf8_text_names_the_path() {
    assert_eq!(
        sidecar_not_utf8_text(Path::new("/tmp/tessera/sidecar.db")),
        "search sidecar: /tmp/tessera/sidecar.db is not UTF-8"
    );
}
