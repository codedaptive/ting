//! Tests of `folder_key`: pure path arithmetic. The default folder's own name is a row only while this process has no
//! `CCTING_DIR` (the test never sets it: the env is shared by every test thread).

use std::path::Path;

use builder_folder::folder_key;

#[test]
fn folder_key_names_only_a_folder_other_than_the_default() {
    let root = Path::new("/r");
    let mut rows: Vec<(Option<&str>, Option<&str>)> = vec![
        (None, None),
        (Some(""), None),
        (Some("  "), None),
        (Some("cg-alt"), Some("cg-alt")),
        (Some(" cg-alt "), Some("cg-alt")),
    ];
    if std::env::var_os("CCTING_DIR").is_none() {
        rows.extend([(Some(::store::location::DEFAULT_INDEX_DIR), None), (Some("a/b"), None)]);
    }
    for (folder, expected) in rows {
        assert_eq!(folder_key(root, folder).as_deref(), expected, "{folder:?}");
    }
}
