use tool_orphans_fake::{edge, node, FakeIo, FakeStore};
use tool_orphans_references::references::find_references;

#[test]
fn an_import_renaming_a_symbol_is_a_place_but_calls_through_the_alias_are_not() {
    let mut import = edge("file", "f", "use.py", "m.py", "imports", 1, 2);
    import.recorded_line = Some(1);
    import.column = Some(24);
    let mut call = edge("file", "f", "use.py", "m.py", "calls", 1, 2);
    call.recorded_line = Some(2);
    let store = FakeStore {
        nodes: vec![node("f", "helper", "function", "m.py", 1, 1, "python")],
        uses: vec![import.clone(), import, call],
        ..Default::default()
    };
    let mut io = FakeIo::default();
    io.sources.insert("m.py".into(), "def helper(): pass".into());
    io.sources.insert("use.py".into(), "from m import helper as h\nh()".into());
    let places = find_references(&store, &io, "f").unwrap();
    let actual: Vec<_> = places.iter().map(|p| (p.kind, p.line, p.col, p.end_col, p.verified)).collect();
    assert_eq!(actual, [("definition", 1, 4, 10, true), ("import", 1, 14, 20, true)]);
}

#[test]
fn missing_symbol_has_no_places() {
    assert!(find_references(&FakeStore::default(), &FakeIo::default(), "absent").unwrap().is_empty());
}
