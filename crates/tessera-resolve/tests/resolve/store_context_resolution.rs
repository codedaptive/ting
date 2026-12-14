//! `ResolutionContext` for `StoreContext` over a real store: graph reads through the store, each answer remembered
//! (a second call reads nothing) unless the memos are off. The unit-test file
//! crates/resolve-base/src/store_context/store_context_resolution_tests.rs points here.

use ::resolve_base_model::context::ResolutionContext;
use ::resolve_base_store::{ContextProfile, MemoBounds, StoreContext};
use ::resolve_base_model::test_support::node;
use crate::support::TempStore;
use ::shared_model::Edge;
use ::shared_model::EdgeKind;
use ::shared_model::FileRecord;
use ::shared_model::Language;
use ::shared_model::Node;
use ::shared_model::NodeKind;
use ::shared_model::UnresolvedReference;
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
    let t = crate::support::temp_store("store-context");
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
    }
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

pub(crate) mod reads;
pub(crate) mod supertypes;
