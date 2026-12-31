// codechi:test zut
//! Tests of `index_folder` for a named folder (the default rows read the shared process env; see its header).

use super::index_folder;

#[test]
fn index_folder_is_the_named_folder() {
    let rows: [(Option<&str>, &str); 2] = [(Some("cg-alt"), "cg-alt"), (Some(" cg-alt "), "cg-alt")];
    for (folder, expected) in rows {
        assert_eq!(index_folder(folder).as_deref(), Some(expected), "{folder:?}");
    }
}
