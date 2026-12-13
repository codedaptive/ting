use super::*;

pub(super) fn serial_outcome(existing: bool) {
    let tree = temp_tree("search-rebuild-outcome");
    let root = tree.root.join("repo");
    repository(&root);
    let store = Store::open_writer(&tree.root.join("index.db")).unwrap();
    let options = IndexOptions::default();
    if existing {
        let first = index_repo(&root, &store, &options, &mut NoSearchSink, &mut |_| {}, None).unwrap();
        assert!(first.success && first.warnings.is_empty(), "{first:?}");
        write(&root, "src/helper.rs", "pub fn helper() {}\n");
    }
    let mut sink = RecordingSearchSink::default();
    let result = index_repo(&root, &store, &options, &mut sink, &mut |_| {}, None).unwrap();
    assert!(result.success && result.warnings.is_empty(), "{result:?}");
    assert_outcome(&store, &sink.calls);
}

pub(super) fn serial_cases(cases: &mut crate::Cases) {
    for (name, existing) in [("fresh_store", false), ("after_edit_on_existing_store", true)] {
        cases.check(name, move || serial_outcome(existing));
    }
}
