//! A cold build synthesizes callback edges (sync-cold-build-synthesis; fork 4fdda779, `src/index.ts`:821-840 and
//! 882-891, `src/resolution/index.ts`:3225-3245): after resolution, an interface method gets a heuristic `calls` edge
//! to the method of the same name on a type that implements the interface, the shape of
//! `crates/resolve/src/synthesis/synthesize_store_tests.rs` `project()`, here extracted from real source into a real
//! store. The build counts the edges synthesis wrote under `by_method["callback-synthesis"]`, and its
//! `edges_created` is the store's whole edge count.

use ::index_build::index_repo;
use ::index_types::{IndexOptions, IndexResult, ResolutionOutcome};
use ::index_search::NoSearchSink;
use ::shared_model::{EdgeKind, Node, Provenance};
use ::store_handle::Store;

use crate::support::{temp_tree, write};

/// Cold-builds `files` with the default options into a fresh store.
fn cold_build(name: &str, files: &[(&str, &str)]) -> (crate::support::TempTree, Store, IndexResult) {
    let tree = temp_tree(name);
    let root = tree.root.join("repo");
    for (path, body) in files {
        write(&root, path, body);
    }
    let store = Store::open_writer(&tree.root.join("index.db")).unwrap();
    let result = index_repo(&root, &store, &IndexOptions::default(), &mut NoSearchSink, &mut |_| {}, None).unwrap();
    (tree, store, result)
}

/// The one method named `name` in `file` whose qualified name starts with `owner`.
fn method(store: &Store, file: &str, owner: &str, name: &str) -> Node {
    let found: Vec<Node> = store
        .nodes_by_name(name)
        .unwrap()
        .into_iter()
        .filter(|n| n.file_path == file && n.qualified_name.starts_with(owner))
        .collect();
    assert_eq!(found.len(), 1, "one {owner}.{name} in {file}: {found:#?}");
    found.into_iter().next().unwrap()
}

/// Every assertion of the handback's item 1, for the interface method `base` and the implementing method `concrete`.
fn assert_synthesized(store: &Store, result: &IndexResult, base: &Node, concrete: &Node) {
    assert!(result.success, "{result:?}");
    assert!(result.warnings.is_empty(), "{:?}", result.warnings);
    let synthesized: Vec<_> = store
        .edges_out(&base.id, &[EdgeKind::Calls])
        .unwrap()
        .into_iter()
        .filter(|e| e.target == concrete.id)
        .collect();
    assert_eq!(synthesized.len(), 1, "one calls edge {} -> {}", base.qualified_name, concrete.qualified_name);
    assert_eq!(synthesized[0].provenance, Some(Provenance::Heuristic), "{:?}", synthesized[0]);
    let ResolutionOutcome::Ran(run) = &result.resolution else { panic!("resolution ran: {:?}", result.resolution) };
    let written = run.stats.by_method.get("callback-synthesis").copied().unwrap_or(0);
    assert!(written >= 1, "callback-synthesis counted {written}: {:?}", run.stats.by_method);
    assert_eq!(result.edges_created, store.counts().unwrap().edges, "edges_created is the store's edge count");
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    cases.check("rit_a_typescript_cold_build_synthesizes_the_interface_to_implementation_edge", move || {
        let source = "export interface Source {\n  read(): number;\n}\n\nexport class File implements Source {\n  read(): number {\n    return 1;\n  }\n}\n\nexport function run(s: Source): number {\n  return s.read();\n}\n";
        let (_tree, store, result) = cold_build("synthesis-ts", &[("src/lib.ts", source)]);
        let base = method(&store, "src/lib.ts", "Source", "read");
        let concrete = method(&store, "src/lib.ts", "File", "read");
        assert_synthesized(&store, &result, &base, &concrete);
    });

    cases.check("rit_a_rust_cold_build_synthesizes_the_trait_to_implementation_edge", move || {
        let source = "pub trait Source {\n    fn read(&self) -> u32;\n}\n\npub struct File;\n\nimpl Source for File {\n    fn read(&self) -> u32 {\n        1\n    }\n}\n\npub fn run(s: &dyn Source) -> u32 {\n    s.read()\n}\n";
        let (_tree, store, result) = cold_build("synthesis-rs", &[("src/lib.rs", source)]);
        let base = method(&store, "src/lib.rs", "Source", "read");
        let concrete = method(&store, "src/lib.rs", "File", "read");
        assert_synthesized(&store, &result, &base, &concrete);
    });
}
