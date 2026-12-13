use shared::{EdgeKind, Node, NodeKind, ReferenceKind, UnresolvedReference};
use store_overlay::LayeredStore;
use store_graph_adapter::native::IndexRead;
use store_types::NameSubstringOptions;
fn sorted<T: std::fmt::Debug>(mut rows: Vec<T>) -> Vec<T> {
    rows.sort_by_key(|row| format!("{row:?}"));
    rows
}

fn refs_without_ids(mut rows: Vec<UnresolvedReference>) -> Vec<UnresolvedReference> {
    for row in &mut rows {
        row.row_id = None;
    }
    rows
}

/// Every read on `layer`, then on the overlay write handle it becomes (`LayeredStore::into_store`), against `full`.
pub(super) fn compare_reads(full: &dyn IndexRead, layer: LayeredStore) {
    compare(full, &layer);
    compare(full, &layer.into_store());
}

fn compare(full: &dyn IndexRead, layer: &dyn IndexRead) {
    let ids = ["a", "b", "c", "d", "new", "x", "missing"];
    for id in ids {
        assert_eq!(layer.node_by_id(id).unwrap(), full.node_by_id(id).unwrap());
        assert_eq!(layer.edges_out(id, &[]).unwrap(), full.edges_out(id, &[]).unwrap());
        assert_eq!(layer.edges_in(id, &[]).unwrap(), full.edges_in(id, &[]).unwrap());
        let kinds = [ReferenceKind::Edge(EdgeKind::Calls)];
        assert_eq!(
            refs_without_ids(layer.references_from(id, &kinds).unwrap()),
            refs_without_ids(full.references_from(id, &kinds).unwrap())
        );
    }
    let by_id = |mut nodes: Vec<Node>| {
        nodes.sort_by(|x, y| x.id.cmp(&y.id));
        nodes
    };
    assert_eq!(by_id(layer.nodes_by_ids(&ids).unwrap()), by_id(full.nodes_by_ids(&ids).unwrap()));
    for path in ["a.ts", "b.ts", "c.ts", "d.ts", "new.ts", "missing.ts"] {
        assert_eq!(layer.nodes_by_file(path).unwrap(), full.nodes_by_file(path).unwrap());
        assert_eq!(layer.file_by_path(path).unwrap(), full.file_by_path(path).unwrap());
    }
    for name in ["alpha", "beta", "gamma", "delta", "renamed", "missing"] {
        assert_eq!(layer.nodes_by_name(name).unwrap(), full.nodes_by_name(name).unwrap());
        assert_eq!(layer.nodes_by_lower_name(name).unwrap(), full.nodes_by_lower_name(name).unwrap());
        for path in ["a.ts", "b.ts", "new.ts"] {
            let qualified = format!("{path}::{name}");
            assert_eq!(
                layer.nodes_by_qualified_name(&qualified).unwrap(),
                full.nodes_by_qualified_name(&qualified).unwrap()
            );
        }
    }
    assert_eq!(layer.nodes_by_kind(NodeKind::Function).unwrap(), full.nodes_by_kind(NodeKind::Function).unwrap());
    for prefix in ["", "a", "missing"] {
        let actual = layer.nodes_by_name_prefix(prefix, 100).unwrap();
        let expected = full.nodes_by_name_prefix(prefix, 100).unwrap();
        assert_eq!(
            actual.iter().map(|n| &n.name).collect::<Vec<_>>(),
            expected.iter().map(|n| &n.name).collect::<Vec<_>>()
        );
        assert_eq!(sorted(actual), sorted(expected));
    }
    assert_eq!(
        layer.nodes_by_name_substring("a", &NameSubstringOptions::default()).unwrap(),
        full.nodes_by_name_substring("a", &NameSubstringOptions::default()).unwrap()
    );
    assert_eq!(sorted(layer.edges_out_of(&ids, &[]).unwrap()), sorted(full.edges_out_of(&ids, &[]).unwrap()));
    assert_eq!(sorted(layer.edges_into(&ids, &[]).unwrap()), sorted(full.edges_into(&ids, &[]).unwrap()));
    assert_eq!(layer.edges_of_kind(&[]).unwrap(), full.edges_of_kind(&[]).unwrap());
    assert_eq!(layer.all_files().unwrap(), full.all_files().unwrap());
    assert_eq!(layer.file_hashes().unwrap(), full.file_hashes().unwrap());
    assert_eq!(layer.cobol_files_by_stem("missing").unwrap(), full.cobol_files_by_stem("missing").unwrap());
    assert_eq!(layer.dominant_file().unwrap(), full.dominant_file().unwrap());
    assert_eq!(layer.counts().unwrap(), full.counts().unwrap());
    assert_eq!(layer.node_kind_counts().unwrap(), full.node_kind_counts().unwrap());
    assert_eq!(layer.edge_kind_counts().unwrap(), full.edge_kind_counts().unwrap());
    assert_eq!(layer.file_language_counts().unwrap(), full.file_language_counts().unwrap());
    assert_eq!(layer.parsed_file_counts().unwrap(), full.parsed_file_counts().unwrap());
    let named = |rows: Vec<(UnresolvedReference, Node)>| {
        rows.into_iter()
            .map(|(mut row, node)| {
                row.row_id = None;
                (row, node)
            })
            .collect::<Vec<_>>()
    };
    let tails = ["alpha", "beta", "missing"];
    assert_eq!(
        named(layer.failed_references_named(&tails).unwrap()),
        named(full.failed_references_named(&tails).unwrap())
    );
    let kinds = [ReferenceKind::Edge(EdgeKind::Calls)];
    assert_eq!(
        refs_without_ids(layer.failed_references_from_nodes(&ids, &kinds).unwrap()),
        refs_without_ids(full.failed_references_from_nodes(&ids, &kinds).unwrap())
    );
    assert_eq!(layer.last_indexed_at().unwrap(), full.last_indexed_at().unwrap());
    for shadowed in [&[][..], &["a.ts"][..]] {
        assert_eq!(layer.search_totals(shadowed).unwrap(), full.search_totals(shadowed).unwrap());
        assert_eq!(
            layer.term_document_counts(&["alpha", "beta", "missing"], shadowed).unwrap(),
            full.term_document_counts(&["alpha", "beta", "missing"], shadowed).unwrap()
        );
        assert_eq!(
            layer.prefix_document_counts(&["", "a", "mis"], shadowed).unwrap(),
            full.prefix_document_counts(&["", "a", "mis"], shadowed).unwrap()
        );
    }
    for filter in [None, Some(true), Some(false)] {
        let mut l_after = 0;
        let mut f_after = 0;
        loop {
            let mut l = layer.pending_references_after(l_after, 1, filter).unwrap();
            let mut f = full.pending_references_after(f_after, 1, filter).unwrap();
            assert_eq!(l.len(), f.len());
            if l.is_empty() {
                break;
            }
            let l_id = l[0].row_id.unwrap();
            let f_id = f[0].row_id.unwrap();
            assert!(l_id > l_after && f_id > f_after);
            l_after = l_id;
            f_after = f_id;
            l[0].row_id = None;
            f[0].row_id = None;
            assert_eq!(l, f);
        }
    }
    let mut l_after = 0;
    let mut f_after = 0;
    loop {
        let mut l = layer.node_catalog_after(l_after, 1).unwrap();
        let mut f = full.node_catalog_after(f_after, 1).unwrap();
        assert_eq!(l.len(), f.len());
        if l.is_empty() {
            break;
        }
        assert!(l[0].row_id > l_after && f[0].row_id > f_after);
        l_after = l[0].row_id;
        f_after = f[0].row_id;
        l[0].row_id = 0;
        f[0].row_id = 0;
        assert_eq!(l, f);
    }
}
