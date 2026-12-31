// codechi:test rit
use super::test_support::{with_first, WRITES};
use super::{named_children, read_data_items};
use ::extract_base::tree_sitter::WalkSource;

/// `WRITES`'s WORKING-STORAGE: the COPY is no item; levels read as numbers; names trimmed.
#[test]
fn zut_entries_as_items() {
    let items = with_first(WRITES, "working_storage_section", |section| {
        read_data_items(&named_children(section), WalkSource::utf8(WRITES))
            .into_iter()
            .map(|item| item.map(|item| format!("{} {:?}", item.level, item.name)))
            .collect::<Vec<_>>()
    });
    let expected = [
        None,
        Some("1 Some(\"WS-A\")"),
        Some("5 Some(\"FILLER\")"),
        Some("88 Some(\"WS-F\")"),
        Some("5 Some(\"WS-B\")"),
        Some("66 Some(\"WS-R\")"),
        Some("1 Some(\"WS-T\")"),
    ];
    assert_eq!(items, expected.map(|item| item.map(str::to_owned)));
}
