use tool_orphans_fake::{edge, node, FakeIo, FakeStore};
use tool_orphans_graph::{
    cached_nodes, conforming_types, counted_uses, external_by_type, file_lines, file_parse, file_text,
    inside_of, prepare_run, RunState, Span,
};
use tool_orphans_model::OrphansStore;

#[test]
fn files_cache_lines_missing_text_and_only_selected_parses() {
    let store = FakeStore { nodes: vec![node("f", "work", "function", "a.rs", 1, 1, "rust")], ..Default::default() };
    let mut io = FakeIo::default();
    io.sources.insert("a.rs".into(), "fn work() {}\r\n\n".into());
    let mut run = RunState::new(&store, &io);
    assert!(file_parse(&mut run, "rust", "a.rs").is_none());
    assert!(file_text(&mut run, "gone").is_none());
    assert!(file_lines(&mut run, "gone").is_none());
    let lines = file_lines(&mut run, "a.rs").unwrap();
    assert_eq!(&*lines, ["fn work() {}", "", ""]);
    assert!(std::rc::Rc::ptr_eq(&lines, &file_lines(&mut run, "a.rs").unwrap()));
    prepare_run(&mut run, store.nodes_by_ids(&["f".into()]).unwrap()).unwrap();
    assert!(file_parse(&mut run, "rust", "a.rs").is_some());
    assert!(file_parse(&mut run, "swift", "a.rs").is_none());
}

#[test]
fn cached_ids_preserve_input_order_and_skip_missing_nodes() {
    let store = FakeStore { nodes: vec![node("f", "work", "method", "a.rs", 2, 3, "rust")], ..Default::default() };
    let io = FakeIo::default();
    let mut run = RunState::new(&store, &io);
    let ids = ["f", "absent", "f"].map(String::from);
    assert_eq!(cached_nodes(&mut run, &ids).unwrap(), [store.nodes[0].clone(), store.nodes[0].clone()]);
}

#[test]
fn prepared_members_count_only_outside_uses_and_inherit_conformances() {
    let mut store = FakeStore {
        nodes: vec![node("m", "fmt", "method", "a.rs", 2, 3, "rust"), node("t", "T", "struct", "a.rs", 1, 4, "rust")],
        uses: vec![edge("x", "m", "b.rs", "a.rs", "calls", 1, 1), edge("m", "m", "a.rs", "a.rs", "calls", 2, 3)],
        ..Default::default()
    };
    store.relate("t", "m", "contains");
    store.failed.push(tool_orphans_fake::unresolved_base(&store.nodes[1], "Display"));
    let io = FakeIo::default();
    let mut run = RunState::new(&store, &io);
    let added = prepare_run(&mut run, store.nodes_by_ids(&["m".into()]).unwrap()).unwrap();
    assert_eq!(counted_uses(&mut run, &added[0]), [store.uses[0].clone()]);
    assert_eq!(conforming_types(&mut run, &added[0]), [store.nodes[1].clone()]);
    assert_eq!(external_by_type(&mut run, &added).unwrap(), [("t".into(), vec!["Display".into()])].into());
    let mut span = Span { start_line: 2, start_column: 0, end_line: 3, end_column: 80 };
    assert!(inside_of(&run, &added[0], "other", "a.rs", &span));
    span.end_column += 1;
    assert!(!inside_of(&run, &added[0], "other", "a.rs", &span));
    assert!(inside_of(&run, &store.nodes[1], "m", "elsewhere", &span));
}
