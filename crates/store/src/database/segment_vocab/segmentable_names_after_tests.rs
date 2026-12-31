// codechi:test zit
use super::segmentable_names_after::segmentable_names_after;
use super::test_memory::{memory_rows, put_node};

#[test]
fn zut_segment_vocab_page_is_ordered_distinct_and_skips_file_and_import() {
    let (_kit, rows) = memory_rows();
    put_node(rows.as_ref(), "1", "function", "beta");
    put_node(rows.as_ref(), "2", "class", "alpha");
    put_node(rows.as_ref(), "3", "method", "beta");
    put_node(rows.as_ref(), "4", "file", "aaa.ts");
    put_node(rows.as_ref(), "5", "import", "./zeta");
    put_node(rows.as_ref(), "6", "variable", "gamma");
    assert_eq!(segmentable_names_after(rows.as_ref(), None, 10).unwrap(), ["alpha", "beta", "gamma"]);
}

#[test]
fn zut_segment_vocab_pages_by_key_cover_every_name_once() {
    let (_kit, rows) = memory_rows();
    for (id, name) in [("1", "a"), ("2", "b"), ("3", "b"), ("4", "b"), ("5", "c"), ("6", "d")] {
        put_node(rows.as_ref(), id, "function", name);
    }
    // Two node rows per page: two of "b"'s three rows fall past the first page, yet "b" comes once.
    let mut pages = Vec::new();
    let mut after: Option<String> = None;
    loop {
        let page = segmentable_names_after(rows.as_ref(), after.as_deref(), 2).unwrap();
        let Some(last) = page.last().cloned() else { break };
        pages.push(page);
        after = Some(last);
    }
    assert_eq!(pages, [vec!["a", "b"], vec!["c", "d"]]);
}
