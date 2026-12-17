//! Public resolve driver + real Store outcomes.
//! Private worker messages, failure injection and start/read counters are not tested here.

mod fallback;
mod fold_wal;
pub(crate) mod hierarchy;
pub(crate) mod matrix;
pub(crate) mod phases;
pub(crate) mod transactions;

use ::resolve_store_parallel::resolve_store_references_parallel;
use ::resolve_store_driver::{resolve_store_references_with_progress, ParallelResolve};
use ::resolve_store_results::StoreResolution;
use ::resolve_base_resolver::JsImportResolver;
use ::resolve_base_store::StoreContext;
use shared_model::fixtures::node;
use crate::support::TempStore;
use ::shared_model::{EdgeKind, Language, NodeKind, UnresolvedReference};
use ::graph_data::StoreBatch;
use rusqlite::{types::Value, Connection};

fn reference(from: &str, name: &str, kind: EdgeKind, line: u32) -> UnresolvedReference {
    UnresolvedReference {
        from_node_id: from.into(),
        reference_name: name.into(),
        reference_kind: kind.into(),
        line,
        column: 4,
        file_path: Some("a.ts".into()),
        language: Some(Language::Typescript),
        candidates: None,
        row_id: None,
    }
}

fn seed(label: &str, references: &[UnresolvedReference]) -> TempStore {
    let t = crate::support::temp_store(label);
    let nodes = [
        node(
            "caller",
            NodeKind::Function,
            "run",
            "a.ts::run",
            "a.ts",
            Language::Typescript,
            1,
        ),
        node(
            "util",
            NodeKind::Function,
            "helper",
            "u.ts::helper",
            "u.ts",
            Language::Typescript,
            1,
        ),
    ];
    t.store
        .write_batch(&StoreBatch {
            nodes: &nodes,
            references,
            ..StoreBatch::default()
        })
        .unwrap();
    assert_eq!(
        t.store.counts().unwrap().pending_references,
        references.len()
    );
    t
}

// The literal calls-only fixture.
fn mixed(label: &str) -> TempStore {
    seed(
        label,
        &[
            reference("caller", "helper", EdgeKind::Calls, 2),
            reference("caller", "helper", EdgeKind::Calls, 2),
            reference("caller", "ghost", EdgeKind::Calls, 4),
            reference("nobody", "helper", EdgeKind::Calls, 9),
        ],
    )
}

fn calls(label: &str, count: u32) -> TempStore {
    let refs: Vec<_> = (1..=count)
        .map(|line| reference("caller", "helper", EdgeKind::Calls, line))
        .collect();
    seed(label, &refs)
}

fn parallel(
    t: &TempStore,
    workers: usize,
    chunk: usize,
    min_refs: usize,
    batch: usize,
) -> (StoreResolution, Vec<usize>) {
    let mut reports = Vec::new();
    let out = resolve_store_references_parallel(
        &t.store,
        &t.root(),
        ParallelResolve {
            workers,
            chunk,
            min_refs,
        },
        batch,
        &mut |n| reports.push(n),
    )
    .unwrap();
    (out, reports)
}

fn sequential(t: &TempStore, batch: usize) -> StoreResolution {
    let ctx = StoreContext::new(&t.store, t.root());
    let imports = JsImportResolver::new();
    resolve_store_references_with_progress(&resolve_store_parallel::store_writer(&t.store), &ctx, Some(&imports), batch, &mut |_| {})
        .unwrap()
}

fn table(t: &TempStore, name: &str) -> Vec<Vec<Value>> {
    assert!(matches!(name, "edges" | "unresolved_refs"));
    let raw = Connection::open(t.store.path()).unwrap();
    let mut query = raw
        .prepare(&format!("SELECT * FROM {name} ORDER BY id"))
        .unwrap();
    let columns = query.column_count();
    query
        .query_map([], |row| (0..columns).map(|i| row.get(i)).collect())
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap()
}

fn snapshot(t: &TempStore) -> (Vec<Vec<Value>>, Vec<Vec<Value>>) {
    (table(t, "edges"), table(t, "unresolved_refs"))
}

fn assert_mixed(t: &TempStore, out: &StoreResolution) {
    assert_eq!(
        (out.stats.total, out.stats.resolved, out.stats.unresolved),
        (4, 3, 1)
    );
    assert_eq!(
        (
            out.edges,
            out.duplicate_edges,
            out.deleted,
            out.parked,
            out.dropped_edges
        ),
        (1, 1, 3, 1, 1)
    );
    assert_eq!(out.counts.pending_references, 0);
    let edges = t.store.edges_out("caller", &[EdgeKind::Calls]).unwrap();
    assert_eq!(edges.len(), 1);
    assert_eq!(edges[0].target, "util");
    assert_eq!((edges[0].line, edges[0].column), (Some(2), Some(4)));
    assert_eq!(
        edges[0].metadata.as_ref().unwrap()["resolvedBy"],
        "exact-match"
    );
}

fn assert_progress(reports: &[usize], total: usize) {
    assert_eq!(reports.last(), Some(&total));
    let mut previous = 0;
    for &n in reports {
        assert!(n > previous && n - previous <= 100, "{previous} -> {n}");
        previous = n;
    }
}

// Real extraction supplies the Rust symbols. Explicit stored references control prerequisite ordering,
// including a probe that observes Tool before its Base edge exists (the original resolve fixture).
fn inheritance(label: &str, copies: usize, probe: bool) -> TempStore {
    let t = crate::support::temp_store(label);
    let path = "chain.rs";
    let text = "struct Base;\nimpl Base { fn inherited(&self) {} }\nstruct Tool;\nimpl Tool { fn new() -> Tool { Tool } }\nfn caller() {}\n";
    t.write(path, text);
    let found = ::extract_base::kernel_parse::extract_file(path, text, Language::Rust).unwrap();
    let id = |name: &str| {
        found
            .nodes
            .iter()
            .find(|n| n.name == name)
            .unwrap()
            .id
            .clone()
    };
    let mut refs = Vec::new();
    for (from, name, kind, line) in [
        ("caller", "Tool::new().inherited", EdgeKind::Extends, 1),
        ("Tool", "Base", EdgeKind::Extends, 2),
        ("caller", "Tool::new().inherited", EdgeKind::Calls, 3),
    ] {
        if line == 1 && !probe {
            continue;
        }
        for _ in 0..copies {
            let mut r = reference(&id(from), name, kind, line);
            r.file_path = Some(path.into());
            r.language = Some(Language::Rust);
            refs.push(r);
        }
    }
    t.store
        .write_batch(&StoreBatch {
            nodes: &found.nodes,
            edges: &found.edges,
            references: &refs,
            ..StoreBatch::default()
        })
        .unwrap();
    assert_eq!(
        t.store.counts().unwrap().pending_references,
        copies * if probe { 3 } else { 2 }
    );
    t
}

fn symbol(t: &TempStore, name: &str) -> String {
    let nodes = t.store.nodes_by_name(name).unwrap();
    assert_eq!(nodes.len(), 1, "unique {name}: {nodes:?}");
    nodes[0].id.clone()
}

fn assert_inherited(t: &TempStore) {
    let caller = symbol(t, "caller");
    let inherited = symbol(t, "inherited");
    let edges = t.store.edges_out(&caller, &[EdgeKind::Calls]).unwrap();
    assert_eq!(edges.len(), 1, "one inherited call: {edges:?}");
    assert_eq!(edges[0].target, inherited);
    let tool = symbol(t, "Tool");
    let base = symbol(t, "Base");
    assert!(t
        .store
        .edges_out(&tool, &[EdgeKind::Extends])
        .unwrap()
        .iter()
        .any(|e| e.target == base));
}
