// codechi:test zut
//! Tests of `named_folder`: pure.

use super::named_folder;

#[test]
fn named_folder_trims_and_drops_blank() {
    let rows: [(Option<&str>, Option<&str>); 5] = [
        (Some("cg-alt"), Some("cg-alt")),
        (Some("  cg-alt "), Some("cg-alt")),
        (Some(""), None),
        (Some("  "), None),
        (None, None),
    ];
    for (folder, expected) in rows {
        assert_eq!(named_folder(folder), expected, "{folder:?}");
    }
}
