// codechi:test zit
//! `require_layer_kind`: an index open refuses an overlay, an overlay open refuses anything else.

use std::path::Path;

use crate::database::base::require_layer_kind::require_layer_kind;
use crate::database::StoreError;

#[test]
fn a_file_with_no_store_is_an_index() {
    let path = Path::new("/p/new.db");
    assert!(require_layer_kind(None, path, false).is_ok());
    assert!(matches!(require_layer_kind(None, path, true),
        Err(StoreError::NotAnOverlay { path: p }) if p == path));
}
