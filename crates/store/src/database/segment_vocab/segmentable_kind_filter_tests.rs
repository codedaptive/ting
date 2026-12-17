// codechi:test zit
use super::segmentable_kind_filter::segmentable_kind_filter;
use super::test_memory::{memory_rows, put_node, text};

#[test]
fn zut_segment_vocab_filter_keeps_every_kind_but_file_and_import() {
    let (_kit, rows) = memory_rows();
    for kind in ["file", "import", "class", "function", "variable", "module"] {
        put_node(rows.as_ref(), kind, kind, kind);
    }
    let found = rows.query_projected("nodes", &["id"], Some(&segmentable_kind_filter()), &[], None, None).unwrap();
    let mut ids: Vec<String> = found.iter().map(|row| text(row, "id")).collect();
    ids.sort();
    assert_eq!(ids, ["class", "function", "module", "variable"]);
}
