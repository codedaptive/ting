// codechi:test zut
use std::ffi::OsStr;

use crate::discover::index_folder_from;

#[test]
fn names_the_index_folder_a_ccting_dir_value_sets() {
    #[cfg_attr(not(unix), allow(unused_mut))]
    let mut rows: Vec<(&str, Option<&OsStr>, &str)> = vec![
        ("unset", None, ".ccting"),
        ("plain name", Some(OsStr::new(".idx")), ".idx"),
        ("plain sibling-style name", Some(OsStr::new(".ccting-wsl")), ".ccting-wsl"),
        ("slash path", Some(OsStr::new("a/b")), ".ccting"),
        ("backslash path", Some(OsStr::new("a\\b")), ".ccting"),
        ("empty", Some(OsStr::new("")), ".ccting"),
        ("dot", Some(OsStr::new(".")), ".ccting"),
        ("dot dot", Some(OsStr::new("..")), ".ccting"),
    ];
    #[cfg(unix)]
    rows.push((
        "non-UTF-8, read lossily",
        Some(<OsStr as std::os::unix::ffi::OsStrExt>::from_bytes(b"ix\xff")),
        "ix\u{FFFD}",
    ));
    for (row, value, expected) in rows {
        assert_eq!(index_folder_from(value), expected, "row {row:?}");
    }
}
