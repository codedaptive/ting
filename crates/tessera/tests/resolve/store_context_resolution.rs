// codechi:test rit
//! `ResolutionContext` for `StoreContext` over a real store: graph reads through the store, each answer remembered
//! (a second call reads nothing) unless the memos are off. The unit-test file
//! crates/resolve-base/src/store_context/store_context_resolution_tests.rs points here.

use ::resolve_base::context::ResolutionContext;
use ::resolve_base::store_context::{ContextProfile, MemoBounds, StoreContext};
use ::resolve_base::test_support::node;
use ::resolve_base::test_support::TempStore;
use ::shared::Edge;
use ::shared::EdgeKind;
use ::shared::FileRecord;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;
use ::shared::UnresolvedReference;
use ::store::StoreBatch;

fn record(path: &str) -> FileRecord {
    FileRecord {
        path: path.into(),
        content_hash: "h".into(),
        language: Language::Typescript,
        size: 1,
        modified_at: 0,
        indexed_at: 0,
        node_count: 1,
        errors: None,
        test_level: None,
        generated: None,
    }
}

fn edge(source: &str, target: &str, kind: EdgeKind, line: u32) -> Edge {
    Edge {
        source: source.into(),
        target: target.into(),
        kind,
        metadata: None,
        line: Some(line),
        column: Some(0),
        provenance: None,
    }
}

fn ts(id: &str, kind: NodeKind, name: &str, file: &str, line: u32) -> Node {
    node(
        id,
        kind,
        name,
        &format!("{file}::{name}"),
        file,
        Language::Typescript,
        line,
    )
}

/// Two indexed files, a class with an `extends` and an `implements` edge, and files on disk beside them.
fn project() -> TempStore {
    let t = TempStore::new("store-context");
    let nodes = [
        ts("child", NodeKind::Class, "Child", "src/b.ts", 5),
        ts("base", NodeKind::Class, "Base", "src/a.ts", 1),
        ts("iface", NodeKind::Interface, "Shape", "src/a.ts", 9),
        ts("helper", NodeKind::Function, "helper", "src/b.ts", 1),
    ];
    // Stored in kind order (`extends` before `implements`), whatever the write order.
    let edges = [
        edge("child", "iface", EdgeKind::Implements, 5),
        edge("child", "base", EdgeKind::Extends, 5),
        edge("child", "helper", EdgeKind::Calls, 6),
    ];
    let files = [record("src/b.ts"), record("src/a.ts")];
    t.store
        .write_batch(&StoreBatch {
            nodes: &nodes,
            edges: &edges,
            files: &files,
            ..StoreBatch::default()
        })
        .expect("write");
    t.write("src/a.ts", "export class Base {}\n");
    t.write("src/b.ts", "class Child {}\n");
    t.write("tsconfig.json", "{}\n");
    t.write("node_modules/lib/package.json", "{}\n");
    t
}

fn ids(nodes: Vec<Node>) -> Vec<String> {
    nodes.into_iter().map(|n| n.id).collect()
}

#[test]
fn zit_shared_node_reads_reuse_the_owned_memo() {
    use std::sync::Arc;

    let t = project();
    let extra = [ts("base-b", NodeKind::Class, "Base", "src/b.ts", 3)];
    t.store
        .write_batch(&StoreBatch {
            nodes: &extra,
            ..StoreBatch::default()
        })
        .expect("write");

    for (by_name, key, method, read, expected) in [
        (
            true,
            "Base",
            "get_nodes_by_name",
            "nodes_by_name",
            &["base", "base-b"][..],
        ),
        (
            false,
            "src/b.ts",
            "get_nodes_in_file",
            "nodes_by_file",
            &["helper", "base-b", "child"][..],
        ),
    ] {
        let shared = |ctx: &StoreContext<'_>| -> Arc<[Node]> {
            if by_name {
                ctx.shared_nodes_by_name(key)
            } else {
                ctx.shared_nodes_in_file(key)
            }
        };
        let owned = |ctx: &StoreContext<'_>| {
            if by_name {
                ctx.get_nodes_by_name(key)
            } else {
                ctx.get_nodes_in_file(key)
            }
        };
        let warm = StoreContext::new(&t.store, t.root());
        let first = shared(&warm);
        assert_eq!(
            first.iter().map(|n| n.id.as_str()).collect::<Vec<_>>(),
            expected,
            "{method}"
        );
        let profile = warm.profile();
        assert_eq!(profile.reads[read].calls, 1, "{method} first shared read");
        assert_eq!(
            profile.methods[method].memo_hits, 0,
            "{method} first shared read"
        );

        let second = shared(&warm);
        assert!(Arc::ptr_eq(&first, &second), "{method} allocation");
        let profile = warm.profile();
        assert_eq!(profile.reads[read].calls, 1, "{method} second shared read");
        assert_eq!(
            profile.methods[method].memo_hits, 1,
            "{method} second shared read"
        );

        assert_eq!(
            owned(&warm).as_slice(),
            first.as_ref(),
            "{method} owned answer"
        );
        let profile = warm.profile();
        assert_eq!(profile.reads[read].calls, 1, "{method} owned read");
        assert_eq!(profile.methods[method].memo_hits, 2, "{method} owned read");

        let cold = StoreContext::with_memo_bounds(&t.store, t.root(), MemoBounds::none());
        for calls in 1..=2 {
            let answer = shared(&cold);
            assert_eq!(answer.as_ref(), first.as_ref(), "{method} uncached answer");
            let profile = cold.profile();
            assert_eq!(
                profile.reads[read].calls, calls,
                "{method} uncached shared read"
            );
            assert_eq!(
                profile.methods[method].memo_hits, 0,
                "{method} uncached shared read"
            );
        }
        assert_eq!(
            owned(&cold).as_slice(),
            first.as_ref(),
            "{method} uncached owned answer"
        );
        let profile = cold.profile();
        assert_eq!(profile.reads[read].calls, 3, "{method} uncached owned read");
        assert_eq!(profile.methods[method].memo_hits, 0, "{method} uncached owned read");
    }
}

#[test]
fn rit_graph_reads_come_from_the_store() {
    let t = project();
    let ctx = StoreContext::new(&t.store, t.root());
    assert_eq!(ids(ctx.get_nodes_in_file("src/b.ts")), ["helper", "child"]);
    assert_eq!(ids(ctx.get_nodes_by_name("Base")), ["base"]);
    assert_eq!(
        ids(ctx.get_nodes_by_qualified_name("src/a.ts::Shape")),
        ["iface"]
    );
    assert!(ctx.get_nodes_by_name("Missing").is_empty());
    assert_eq!(
        ctx.get_node_by_id("child").map(|n| n.name),
        Some("Child".into())
    );
    assert_eq!(ctx.get_node_by_id("ghost"), None);
    assert_eq!(ctx.get_all_files(), ["src/a.ts", "src/b.ts"]);
    assert!(ctx.is_indexed_file("src/a.ts"));
    assert!(!ctx.is_indexed_file("tsconfig.json"));
    assert!(ctx.take_error().is_none());
}

#[test]
fn zit_nodes_by_lower_name_match_any_spelling_from_one_memo_entry() {
    let t = project();
    let extra = [ts("price", NodeKind::Function, "FormatPrice", "src/a.ts", 4)];
    t.store
        .write_batch(&StoreBatch {
            nodes: &extra,
            ..StoreBatch::default()
        })
        .expect("write");
    let ctx = StoreContext::new(&t.store, t.root());
    for (name, expected, reads, hits) in [
        ("formatprice", &["price"][..], 1, 0),
        ("FORMATPRICE", &["price"][..], 1, 1),
        ("formatPrices", &[][..], 2, 1),
    ] {
        let found: Vec<String> = ctx.shared_nodes_by_lower_name(name).iter().map(|n| n.id.clone()).collect();
        assert_eq!(found, expected, "{name}");
        let profile = ctx.profile();
        assert_eq!(profile.reads["nodes_by_lower_name"].calls, reads, "{name} reads");
        assert_eq!(profile.methods["get_nodes_by_lower_name"].memo_hits, hits, "{name} memo hits");
    }
    assert!(ctx.take_error().is_none());
}

#[test]
fn rit_supertype_nodes_are_the_targets_of_extends_and_implements_edges() {
    let t = project();
    let ctx = StoreContext::new(&t.store, t.root());
    assert_eq!(ids(ctx.get_supertype_nodes("child")), ["base", "iface"]);
    assert!(ctx.get_supertype_nodes("base").is_empty());
}

fn stored_reference(from: &str, name: &str, kind: EdgeKind) -> UnresolvedReference {
    UnresolvedReference {
        from_node_id: from.into(),
        reference_name: name.into(),
        reference_kind: kind.into(),
        line: 1,
        column: 0,
        file_path: Some("src/b.ts".into()),
        language: Some(Language::Typescript),
        candidates: None,
        row_id: None,
        ..Default::default()
    }
}

#[test]
fn rit_unresolved_supertype_names_are_the_nodes_stored_supertype_references() {
    let t = project();
    let references = [
        stored_reference("child", "Zeta", EdgeKind::Implements),
        stored_reference("child", "Alpha", EdgeKind::Extends),
        stored_reference("child", "Alpha", EdgeKind::Implements),
        stored_reference("child", "helper", EdgeKind::Calls),
        stored_reference("base", "Other", EdgeKind::Extends),
    ];
    t.store
        .write_batch(&StoreBatch {
            references: &references,
            ..StoreBatch::default()
        })
        .expect("write");
    let ctx = StoreContext::new(&t.store, t.root());
    assert_eq!(
        ctx.get_unresolved_supertype_names("child"),
        ["Alpha", "Zeta"]
    );
    assert_eq!(ctx.get_unresolved_supertype_names("base"), ["Other"]);
    assert!(ctx.get_unresolved_supertype_names("helper").is_empty());
    assert!(ctx.take_error().is_none());
}

/// Every method once, the same keys each time.
fn ask_everything(ctx: &StoreContext<'_>) {
    ctx.get_nodes_in_file("src/b.ts");
    ctx.get_nodes_by_name("Base");
    ctx.shared_nodes_by_lower_name("base");
    ctx.get_nodes_by_qualified_name("src/a.ts::Shape");
    ctx.get_node_by_id("ghost");
    ctx.get_all_files();
    ctx.is_indexed_file("src/a.ts");
    ctx.read_file("tsconfig.json");
    ctx.file_exists("src/a.ts");
    ctx.is_directory("src");
    ctx.list_directories("");
    ctx.get_supertype_nodes("child");
    ctx.get_unresolved_supertype_names("child");
}

/// Each store and disk read the methods make, the known-names set's `distinct_node_names` among them, and how many
/// times `ask_everything` makes it on a cold context.
const READS: [(&str, u64); 14] = [
    ("nodes_by_file", 1),
    ("distinct_node_names", 1),
    // "Base" is in the known-names set, so its nodes are read by name too.
    ("nodes_by_name", 1),
    ("nodes_by_lower_name", 1),
    ("nodes_by_qualified_name", 1),
    ("node_by_id", 3),
    ("all_files", 1),
    ("disk:read_file", 1),
    // The indexed src/a.ts answers from the known set (fork index.ts:1017-1019).
    ("disk:is_file", 0),
    ("disk:is_dir", 1),
    ("disk:read_dir", 1),
    ("edges_out", 1),
    ("references_from", 1),
    ("file_by_path", 0),
];

#[test]
fn rit_a_second_call_is_a_memo_hit_and_reads_nothing() {
    let t = project();
    let ctx = StoreContext::new(&t.store, t.root());
    ask_everything(&ctx);
    let cold = ctx.profile();
    ask_everything(&ctx);
    let warm = ctx.profile();
    for (read, calls) in READS {
        let count = |p: &ContextProfile| p.reads.get(read).map_or(0, |c| c.calls);
        assert_eq!(count(&cold), calls, "{read} on the cold context");
        assert_eq!(count(&warm), calls, "{read} read again on a hit");
    }
    for (method, counts) in &warm.methods {
        assert_eq!(counts.calls, 2, "{method}");
        let hits = if *method == "is_indexed_file" { 2 } else { 1 };
        assert_eq!(
            counts.memo_hits, hits,
            "{method}: the file list was read by get_all_files"
        );
    }
    assert!(ctx.take_error().is_none());
}

#[test]
fn rit_with_the_memos_off_every_call_reads() {
    let t = project();
    let ctx = StoreContext::with_memo_bounds(&t.store, t.root(), MemoBounds::none());
    ask_everything(&ctx);
    ask_everything(&ctx);
    let profile = ctx.profile();
    assert_eq!(profile.reads["nodes_by_name"].calls, 2);
    assert_eq!(
        profile.reads["file_by_path"].calls, 2,
        "no file list: one lookup per call"
    );
    assert_eq!(profile.reads["node_by_id"].calls, 6);
    assert!(profile.methods.values().all(|c| c.memo_hits == 0));
}

#[test]
fn rit_a_remembered_answer_is_the_stores_answer() {
    let t = project();
    let warm = StoreContext::new(&t.store, t.root());
    let cold = StoreContext::with_memo_bounds(&t.store, t.root(), MemoBounds::none());
    for _ in 0..2 {
        assert_eq!(
            ids(warm.get_nodes_in_file("src/b.ts")),
            ids(cold.get_nodes_in_file("src/b.ts"))
        );
        assert_eq!(ids(warm.get_supertype_nodes("child")), ["base", "iface"]);
        assert_eq!(warm.get_all_files(), cold.get_all_files());
        assert_eq!(
            warm.is_indexed_file("tsconfig.json"),
            cold.is_indexed_file("tsconfig.json")
        );
        assert_eq!(warm.list_directories(""), cold.list_directories(""));
    }
}
