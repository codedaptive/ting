// codechi:test rit
//! A cold build and the same resolution performed without a bulk index window.

mod integration {
    use std::collections::BTreeSet;

    use super::super::index_test_support::{store_in, write};
    use super::super::{index_repo, resolve_step, IndexOptions, ResolutionOutcome};
    use crate::NoSearchSink;
    use ::resolve::synthesis::synthesize_store;
    use ::resolve_base::store_context::StoreContext;
    use ::shared::{EdgeKind, ReferenceKind};
    use ::store::Store;

    type EdgeKey = (String, String, String, String, String, Option<u32>, Option<u32>);
    type ReferenceKey = (String, String, String, String, u32, u32);

    fn graph(store: &Store) -> (BTreeSet<EdgeKey>, BTreeSet<ReferenceKey>) {
        let edges = store.edges_of_kind(&[]).unwrap().into_iter().map(|edge| {
            let source = store.node_by_id(&edge.source).unwrap().unwrap();
            let target = store.node_by_id(&edge.target).unwrap().unwrap();
            (source.file_path, source.qualified_name, target.file_path, target.qualified_name,
             edge.kind.as_str().to_string(), edge.line, edge.column)
        }).collect();
        let mut kinds: Vec<_> = EdgeKind::ALL.iter().copied().map(ReferenceKind::Edge).collect();
        kinds.push(ReferenceKind::FunctionRef);
        let mut references = BTreeSet::new();
        for file in store.all_files().unwrap() {
            for node in store.nodes_by_file(&file.path).unwrap() {
                for reference in store.references_from(&node.id, &kinds).unwrap() {
                    references.insert((file.path.clone(), node.qualified_name.clone(),
                        reference.reference_name, reference.reference_kind.as_str().to_string(),
                        reference.line, reference.column));
                }
            }
        }
        (edges, references)
    }

    #[test]
    fn zit_index_repo_with_window_preserves_resolved_graph_and_unresolved_rows() {
        let (tree, actual) = store_in("index-window-actual");
        let (_reference_tree, reference) = store_in("index-window-reference");
        let root = tree.join("project");
        write(&root, "a.ts", "import { helper } from './u';\nexport function run() {\n  helper();\n  ghost();\n}\n");
        write(&root, "u.ts", "export function helper() {}\n");
        let options = IndexOptions {
            threads: 1, indexed_at: Some(1_000), parallel_resolve: false,
            ..IndexOptions::default()
        };
        let built = actual.with_cold_build(|store| {
            index_repo(&root, store, &options, &mut NoSearchSink, &mut |_| {}, None)
        }).unwrap();
        assert!(built.success, "{built:?}");
        assert!(matches!(built.resolution, ResolutionOutcome::Ran(_)), "{built:?}");

        let mut bare = index_repo(&root, &reference, &IndexOptions { resolve: false, ..options.clone() },
            &mut NoSearchSink, &mut |_| {}, None).unwrap();
        assert!(bare.success, "{bare:?}");
        let outcome = resolve_step(&reference, &root, &options, &mut bare, &mut |_| {});
        assert!(matches!(outcome, ResolutionOutcome::Ran(_)), "{outcome:?}");
        // Resolution off skips synthesis, so this is the reference build's only synthesis pass.
        synthesize_store(&reference, &StoreContext::new(&reference, &root)).unwrap();

        let (edges, references) = graph(&actual);
        let (bare_edges, bare_references) = graph(&reference);
        assert!(!edges.is_empty());
        assert!(!references.is_empty());
        assert!(edges.iter().any(|(from_file, from, to_file, to, kind, line, _)|
            from_file == "a.ts" && from.ends_with("run") && to_file == "u.ts"
                && to.ends_with("helper") && kind == "calls" && *line == Some(3)), "{edges:?}");
        assert!(references.iter().any(|(file, from, name, kind, line, _)|
            file == "a.ts" && from.ends_with("run") && name == "ghost" && kind == "calls" && *line == 4),
            "{references:?}");
        assert_eq!(edges, bare_edges);
        assert_eq!(references, bare_references);
    }
}
