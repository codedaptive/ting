// codechi:test zut
use super::index_block_start;

#[test]
fn index_block_start_cases() {
    let rows: [(&str, Option<usize>); 11] = [
        ("Index: no revision write 0", Some(0)),
        ("body\n\nIndex: abc write 3", Some(6)),
        (
            "Completeness: x\nIndex: a write 1\nIndex: b write 2\n",
            Some(16),
        ),
        (
            "body\n\nCompleteness: c\nStale: a.rs\nFolder: f1\nIndex: i1 write 2",
            Some(22),
        ),
        ("body\nFolder: f1\nIndex: i1 write 2\n", Some(5)),
        ("Folder: f1\nbody\nIndex: a write 1", Some(16)),
        ("{\"hits\":[]}", None),
        ("Index:   complete, built with 1.0 (extraction 3)", None),
        ("Index: a write 1\nFormat: x", None),
        ("Index: a write ١", None),
        ("Index: a write ", None),
    ];
    for (text, expected) in rows {
        assert_eq!(index_block_start(text), expected, "{text:?}");
    }
}
