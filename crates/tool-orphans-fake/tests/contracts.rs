use tool_orphans_fake::{edge, node, FakeIo, FakeStore};
use tool_orphans_model::{contracts, TextHit};

#[test]
fn graph_queries_select_only_the_requested_rows() {
    let mut store = FakeStore {
        nodes: vec![
            node("t", "Widget", "class", "a.rs", 10, 20, "rust"),
            node("m", "run", "method", "a.rs", 10, 20, "rust"),
            node("base", "Base", "class", "b.rs", 10, 20, "rust"),
            node("caller", "invoke", "function", "b.rs", 10, 20, "rust"),
        ],
        uses: vec![
            edge("caller", "m", "b.rs", "a.rs", "calls", 10, 20),
            edge("t", "m", "a.rs", "a.rs", "contains", 10, 20),
            edge("t", "m", "a.rs", "a.rs", "exports", 10, 20),
        ],
        ..Default::default()
    };
    store.hashes.insert("a.rs".into(), Ok("abc".into()));
    store.nodes.extend(contracts::OVERLAPS.map(|(id, kind, start, end)| node(id, id, kind, "a.rs", start, end, "rust")));
    store.relate("t", "base", "implements");
    store.failed.push(tool_orphans_fake::unresolved_base(&store.nodes[0], "pkg::Other"));
    contracts::store(&store);
}

#[test]
fn search_uses_the_pattern_and_cap_and_rename_uses_the_old_path() {
    let mut io = FakeIo::default();
    io.pre_images.insert("old.rs".into(), "before".into());
    io.sources.insert("a.rs".into(), "run\nrun\n".into());
    io.indexed = (1..=2).map(|line| TextHit { path: "a.rs".into(), line, text: "run".into() }).collect();
    contracts::io(&io, true);
}
