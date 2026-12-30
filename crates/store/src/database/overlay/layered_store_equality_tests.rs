// codechi:test rit
mod integration {
    use std::collections::BTreeSet;
    use std::hash::Hash;

    use shared::{Edge, EdgeKind, Language, Node, NodeKind, ReferenceKind, UnresolvedReference};
    use crate::database::test_store::{edge, file, node, reference, writer};
    use crate::test_dir::TestDir;
    use crate::layer_file::OverrideCause;
    use crate::{CountReads, EdgeKey, EdgeReads, EdgeWrites, FileWrites, HideCauses, IndexRead, LayeredStore, NameSubstringOptions, NodeReads, ReferenceKey, ReferenceReads, ReferenceWrites, Store, StoreBatch, SynthesisWrites};

    fn causes<K: Eq + Hash + Clone>(keys: &[K], names: &[&str]) -> HideCauses<K> {
        keys.iter().cloned().zip(names).map(|(key, name)| (key, BTreeSet::from([OverrideCause::Name((*name).into())]))).collect()
    }

    struct Pair {
        _dir: TestDir,
        full: Store,
        layer: LayeredStore,
    }

    fn pair(label: &str) -> Pair {
        let (dir, base) = writer(label);
        let full = Store::open_writer(&dir.join("full.db")).unwrap();
        base.fill_search_counts().unwrap();
        full.fill_search_counts().unwrap();
        let nodes = [node("a", "alpha", "a.ts", 1), node("b", "beta", "b.ts", 1), node("c", "gamma", "c.ts", 1), node("d", "delta", "d.ts", 1)];
        let edges = [edge("b", "a", EdgeKind::Calls, Some(1)), edge("c", "a", EdgeKind::Calls, Some(2)), edge("d", "a", EdgeKind::Calls, Some(3)), edge("a", "b", EdgeKind::References, Some(4))];
        let refs = [reference("b", "missing.alpha", "b.ts"), reference("c", "missing.beta", "c.ts")];
        let files = [file("a.ts", "old"), file("b.ts", "b"), file("c.ts", "c"), file("d.ts", "d")];
        let batch = StoreBatch { nodes: &nodes, edges: &edges, references: &refs, files: &files };
        assert_eq!(FileWrites::write_batch(&base, &batch).unwrap(), FileWrites::write_batch(&full, &batch).unwrap());
        // One reference parked, so the failed-reference reads have a row to compare and the pending ones keep one.
        let parked = [ReferenceKey::from(&refs[0])];
        base.park_references_by_key(&parked, &HideCauses::new()).unwrap();
        full.park_references_by_key(&parked, &HideCauses::new()).unwrap();
        assert_eq!(full.failed_references_from_nodes(&["b"], &[ReferenceKind::Edge(EdgeKind::Calls)]).unwrap().len(), 1);
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        Pair { _dir: dir, full, layer }
    }

    fn sorted<T: std::fmt::Debug>(mut rows: Vec<T>) -> Vec<T> {
        rows.sort_by_key(|row| format!("{row:?}"));
        rows
    }

    fn refs_without_ids(mut rows: Vec<UnresolvedReference>) -> Vec<UnresolvedReference> {
        for row in &mut rows { row.row_id = None; }
        rows
    }

    /// Every read on `layer`, then on the overlay write handle it becomes (`LayeredStore::into_store`), against `full`.
    fn compare_reads(full: &dyn IndexRead, layer: LayeredStore) {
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
            assert_eq!(refs_without_ids(layer.references_from(id, &kinds).unwrap()), refs_without_ids(full.references_from(id, &kinds).unwrap()));
        }
        let by_id = |mut nodes: Vec<Node>| { nodes.sort_by(|x, y| x.id.cmp(&y.id)); nodes };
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
                assert_eq!(layer.nodes_by_qualified_name(&qualified).unwrap(), full.nodes_by_qualified_name(&qualified).unwrap());
            }
        }
        assert_eq!(layer.nodes_by_kind(NodeKind::Function).unwrap(), full.nodes_by_kind(NodeKind::Function).unwrap());
        for prefix in ["", "a", "missing"] {
            let actual = layer.nodes_by_name_prefix(prefix, 100).unwrap();
            let expected = full.nodes_by_name_prefix(prefix, 100).unwrap();
            assert_eq!(actual.iter().map(|n| &n.name).collect::<Vec<_>>(), expected.iter().map(|n| &n.name).collect::<Vec<_>>());
            assert_eq!(sorted(actual), sorted(expected));
        }
        assert_eq!(layer.nodes_by_name_substring("a", &NameSubstringOptions::default()).unwrap(), full.nodes_by_name_substring("a", &NameSubstringOptions::default()).unwrap());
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
        let named = |rows: Vec<(UnresolvedReference, Node)>| rows.into_iter().map(|(mut row, node)| { row.row_id = None; (row, node) }).collect::<Vec<_>>();
        let tails = ["alpha", "beta", "missing"];
        assert_eq!(named(layer.failed_references_named(&tails).unwrap()), named(full.failed_references_named(&tails).unwrap()));
        let kinds = [ReferenceKind::Edge(EdgeKind::Calls)];
        assert_eq!(refs_without_ids(layer.failed_references_from_nodes(&ids, &kinds).unwrap()), refs_without_ids(full.failed_references_from_nodes(&ids, &kinds).unwrap()));
        assert_eq!(layer.last_indexed_at().unwrap(), full.last_indexed_at().unwrap());
        for shadowed in [&[][..], &["a.ts"][..]] {
            assert_eq!(layer.search_totals(shadowed).unwrap(), full.search_totals(shadowed).unwrap());
            assert_eq!(layer.term_document_counts(&["alpha", "beta", "missing"], shadowed).unwrap(), full.term_document_counts(&["alpha", "beta", "missing"], shadowed).unwrap());
            assert_eq!(layer.prefix_document_counts(&["", "a", "mis"], shadowed).unwrap(), full.prefix_document_counts(&["", "a", "mis"], shadowed).unwrap());
        }
        for filter in [None, Some(true), Some(false)] {
            let mut l_after = 0;
            let mut f_after = 0;
            loop {
                let mut l = layer.pending_references_after(l_after, 1, filter).unwrap();
                let mut f = full.pending_references_after(f_after, 1, filter).unwrap();
                assert_eq!(l.len(), f.len());
                if l.is_empty() { break; }
                let l_id = l[0].row_id.unwrap();
                let f_id = f[0].row_id.unwrap();
                assert!(l_id > l_after && f_id > f_after);
                l_after = l_id; f_after = f_id;
                l[0].row_id = None; f[0].row_id = None;
                assert_eq!(l, f);
            }
        }
        let mut l_after = 0;
        let mut f_after = 0;
        loop {
            let mut l = layer.node_catalog_after(l_after, 1).unwrap();
            let mut f = full.node_catalog_after(f_after, 1).unwrap();
            assert_eq!(l.len(), f.len());
            if l.is_empty() { break; }
            assert!(l[0].row_id > l_after && f[0].row_id > f_after);
            l_after = l[0].row_id; f_after = f[0].row_id;
            l[0].row_id = 0; f[0].row_id = 0;
            assert_eq!(l, f);
        }
    }

    fn catch_up_incoming(layer: &LayeredStore) {
        let incoming = [
            edge("b", "a", EdgeKind::Calls, Some(1)),
            edge("c", "a", EdgeKind::Calls, Some(2)),
            edge("d", "a", EdgeKind::Calls, Some(3)),
        ];
        assert_eq!(layer.edges_in("a", &[]).unwrap(), incoming);
        let keys = incoming.each_ref().map(EdgeKey::from);
        assert_eq!(layer.delete_edges_by_key(&keys, &causes(&keys, &["alpha", "alpha", "alpha"])).unwrap(), 3);
    }

    fn incoming_hidden_by_the_delete(layer: &LayeredStore) {
        assert_eq!(layer.edges_in("a", &[]).unwrap(), []);
    }

    fn replace_a(pair: &Pair, name: &str, line: u32) {
        let nodes = [node("a", name, "a.ts", line)];
        let files = [file("a.ts", "new")];
        let batch = StoreBatch { nodes: &nodes, files: &files, ..Default::default() };
        assert_eq!(FileWrites::replace_file_rows(&pair.layer, &["a.ts"], &batch).unwrap(), FileWrites::replace_file_rows(&pair.full, &["a.ts"], &batch).unwrap());
        catch_up_incoming(&pair.layer);
    }

    #[test]
    fn zit_line_shift_matches_full_store() {
        let p = pair("equality-line-shift");
        replace_a(&p, "alpha", 11);
        compare_reads(&p.full, p.layer);
    }

    #[test]
    fn zit_move_file_matches_full_store() {
        let p = pair("equality-move");
        assert_eq!(FileWrites::delete_file_rows(&p.layer, "a.ts").unwrap(), FileWrites::delete_file_rows(&p.full, "a.ts").unwrap());
        incoming_hidden_by_the_delete(&p.layer);
        let nodes = [node("a", "alpha", "new.ts", 1)];
        let files = [file("new.ts", "new")];
        let batch = StoreBatch { nodes: &nodes, files: &files, ..Default::default() };
        assert_eq!(FileWrites::write_batch(&p.layer, &batch).unwrap(), FileWrites::write_batch(&p.full, &batch).unwrap());
        compare_reads(&p.full, p.layer);
    }

    #[test]
    fn zit_rename_with_incoming_edge_matches_full_store() {
        let p = pair("equality-rename");
        replace_a(&p, "renamed", 1);
        compare_reads(&p.full, p.layer);
    }

    #[test]
    fn zit_deleting_target_file_matches_full_store() {
        let p = pair("equality-delete");
        assert_eq!(FileWrites::delete_file_rows(&p.layer, "a.ts").unwrap(), FileWrites::delete_file_rows(&p.full, "a.ts").unwrap());
        incoming_hidden_by_the_delete(&p.layer);
        compare_reads(&p.full, p.layer);
    }

    #[test]
    fn zit_adding_duplicate_name_matches_full_store() {
        let p = pair("equality-duplicate");
        let nodes = [node("new", "alpha", "new.ts", 1)];
        let files = [file("new.ts", "new")];
        let batch = StoreBatch { nodes: &nodes, files: &files, ..Default::default() };
        assert_eq!(FileWrites::write_batch(&p.layer, &batch).unwrap(), FileWrites::write_batch(&p.full, &batch).unwrap());
        compare_reads(&p.full, p.layer);
    }

    #[test]
    fn zit_upserting_base_node_id_at_unshadowed_path_matches_full_store() {
        let (dir, base) = writer("equality-upsert-base-id");
        let full = Store::open_writer(&dir.join("full.db")).unwrap();
        base.fill_search_counts().unwrap();
        full.fill_search_counts().unwrap();
        let nodes = [node("a", "alpha", "a.ts", 1), node("x", "beta", "b.ts", 1)];
        let files = [file("a.ts", "a"), file("b.ts", "b")];
        let edges = [edge("a", "x", EdgeKind::Calls, Some(1)), edge("x", "a", EdgeKind::Calls, Some(2))];
        let before = StoreBatch { nodes: &nodes, files: &files, edges: &edges, ..Default::default() };
        assert_eq!(FileWrites::write_batch(&base, &before).unwrap(), FileWrites::write_batch(&full, &before).unwrap());
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        let nodes = [node("x", "renamed", "c.ts", 5)];
        let files = [file("c.ts", "c")];
        let after = StoreBatch { nodes: &nodes, files: &files, ..Default::default() };
        assert_eq!(FileWrites::write_batch(&layer, &after).unwrap(), FileWrites::write_batch(&full, &after).unwrap());
        assert!(layer.nodes_by_file("b.ts").unwrap().iter().all(|row| row.id != "x"));
        assert_eq!(layer.nodes_by_ids(&["x"]).unwrap(), nodes);
        assert_eq!(layer.counts().unwrap().nodes, 2);
        assert_eq!(layer.counts().unwrap().nodes, full.counts().unwrap().nodes);
        assert_eq!(layer.edges_in("x", &[]).unwrap(), [edges[0].clone()]);
        assert_eq!(layer.edges_out("x", &[]).unwrap(), [edges[1].clone()]);
        compare_reads(&full, layer);
    }

    #[test]
    fn zit_deleting_old_path_of_replaced_node_matches_full_store() {
        let (dir, base) = writer("equality-delete-old-path");
        let full = Store::open_writer(&dir.join("full.db")).unwrap();
        base.fill_search_counts().unwrap();
        full.fill_search_counts().unwrap();
        let nodes = [node("a", "alpha", "a.ts", 1), node("x", "beta", "b.ts", 1)];
        let files = [file("a.ts", "a"), file("b.ts", "b")];
        let edges = [edge("a", "x", EdgeKind::Calls, Some(1)), edge("x", "a", EdgeKind::Calls, Some(2))];
        let before = StoreBatch { nodes: &nodes, files: &files, edges: &edges, ..Default::default() };
        assert_eq!(FileWrites::write_batch(&base, &before).unwrap(), FileWrites::write_batch(&full, &before).unwrap());
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        let nodes = [node("x", "renamed", "c.ts", 5)];
        let files = [file("c.ts", "c")];
        let own_edges = [edge("x", "a", EdgeKind::References, Some(7))];
        let own_refs = [reference("x", "missing.gamma", "c.ts")];
        let after = StoreBatch { nodes: &nodes, files: &files, edges: &own_edges, references: &own_refs };
        assert_eq!(FileWrites::write_batch(&layer, &after).unwrap(), FileWrites::write_batch(&full, &after).unwrap());
        let full_deleted = FileWrites::delete_file_rows(&full, "b.ts").unwrap();
        assert_eq!(full_deleted, 0);
        assert_eq!(FileWrites::delete_file_rows(&layer, "b.ts").unwrap(), full_deleted);
        assert_eq!(layer.node_by_id("x").unwrap(), Some(nodes[0].clone()));
        assert_eq!(full.node_by_id("x").unwrap(), Some(nodes[0].clone()));
        assert_eq!(layer.nodes_by_file("c.ts").unwrap(), full.nodes_by_file("c.ts").unwrap());
        assert!(layer.edges_out("x", &[]).unwrap().contains(&own_edges[0]));
        assert!(layer.edges_in("a", &[]).unwrap().contains(&own_edges[0]));
        let kinds = [ReferenceKind::Edge(EdgeKind::Calls)];
        let refs = refs_without_ids(layer.references_from("x", &kinds).unwrap());
        assert_eq!(refs, own_refs);
    }

    #[test]
    fn zit_replacing_hub_keeps_incoming_edges_until_catch_up() {
        let p = pair("equality-hub");
        replace_a(&p, "alpha", 5);
        compare_reads(&p.full, p.layer);
    }

    #[test]
    fn zit_ranked_search_statistics_match_after_replacement() {
        let p = pair("equality-stats");
        replace_a(&p, "renamed", 3);
        compare_reads(&p.full, p.layer);
    }

    #[test]
    fn zit_rebinding_and_turning_base_edge_into_reference_match_full_store() {
        let p = pair("equality-rebind");
        let old = EdgeKey::from(&edge("b", "a", EdgeKind::Calls, Some(1)));
        assert_eq!(EdgeWrites::delete_edges_by_key(&p.layer, &[old.clone()], &causes(&[old.clone()], &["alpha"])).unwrap(), EdgeWrites::delete_edges_by_key(&p.full, &[old.clone()], &causes(&[old], &["alpha"])).unwrap());
        let nodes = [node("new", "alpha", "new.ts", 1)];
        let files = [file("new.ts", "new")];
        let edges = [edge("b", "new", EdgeKind::Calls, Some(8))];
        let batch = StoreBatch { nodes: &nodes, files: &files, edges: &edges, ..Default::default() };
        assert_eq!(FileWrites::write_batch(&p.layer, &batch).unwrap(), FileWrites::write_batch(&p.full, &batch).unwrap());
        let other = EdgeKey::from(&edge("c", "a", EdgeKind::Calls, Some(2)));
        let refs = [reference("c", "alpha", "c.ts")];
        assert_eq!(ReferenceWrites::replace_edges_by_key_with_references(&p.layer, &[other.clone()], &refs, &causes(&[other.clone()], &["alpha"])).unwrap(), ReferenceWrites::replace_edges_by_key_with_references(&p.full, &[other.clone()], &refs, &causes(&[other], &["alpha"])).unwrap());
        compare_reads(&p.full, p.layer);
    }

    #[test]
    fn zit_removed_duplicate_requeues_parked_base_references() {
        let (dir, base) = writer("equality-requeue");
        let full = Store::open_writer(&dir.join("full.db")).unwrap();
        base.fill_search_counts().unwrap();
        full.fill_search_counts().unwrap();
        let nodes = [node("a", "alpha", "a.ts", 1), node("b", "alpha", "b.ts", 1), node("c", "gamma", "c.ts", 1)];
        let files = [file("a.ts", "a"), file("b.ts", "b"), file("c.ts", "c")];
        let refs = [reference("a", "missing.alpha", "a.ts"), reference("a", "missing.beta", "a.ts"), reference("c", "still.pending", "c.ts")];
        let batch = StoreBatch { nodes: &nodes, files: &files, references: &refs, ..Default::default() };
        assert_eq!(FileWrites::write_batch(&base, &batch).unwrap(), FileWrites::write_batch(&full, &batch).unwrap());
        let keys = [ReferenceKey::from(&refs[0]), ReferenceKey::from(&refs[1])];
        assert_eq!(ReferenceWrites::park_references_by_key(&base, &keys, &HideCauses::new()).unwrap(), ReferenceWrites::park_references_by_key(&full, &keys, &HideCauses::new()).unwrap());
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        assert_eq!(FileWrites::delete_file_rows(&layer, "b.ts").unwrap(), FileWrites::delete_file_rows(&full, "b.ts").unwrap());
        assert_eq!(ReferenceWrites::requeue_parked_references(&layer, Some(&["alpha"])).unwrap(), ReferenceWrites::requeue_parked_references(&full, Some(&["alpha"])).unwrap());
        assert_eq!(ReferenceWrites::requeue_parked_references_by_language(&layer, Language::Typescript, Some(&["beta"]), &BTreeSet::from([OverrideCause::ModuleConfigurationFile("Cargo.toml".into())])).unwrap(), ReferenceWrites::requeue_parked_references_by_language(&full, Language::Typescript, Some(&["beta"]), &BTreeSet::from([OverrideCause::ModuleConfigurationFile("Cargo.toml".into())])).unwrap());
        compare_reads(&full, layer);
    }

    fn synthesized(source: &str, target: &str, line: u32) -> Edge {
        let mut result = edge(source, target, EdgeKind::Calls, Some(line));
        result.metadata = Some(serde_json::json!({"synthesizedBy":"test"}).as_object().unwrap().clone());
        result
    }

    #[test]
    fn zit_whole_graph_synthesis_replace_matches_full_store() {
        let (dir, base) = writer("equality-synthesis");
        let full = Store::open_writer(&dir.join("full.db")).unwrap();
        base.fill_search_counts().unwrap();
        full.fill_search_counts().unwrap();
        let nodes = [node("a", "alpha", "a.ts", 1), node("b", "beta", "b.ts", 1)];
        let files = [file("a.ts", "a"), file("b.ts", "b")];
        let batch = StoreBatch { nodes: &nodes, files: &files, ..Default::default() };
        assert_eq!(FileWrites::write_batch(&base, &batch).unwrap(), FileWrites::write_batch(&full, &batch).unwrap());
        let old = [synthesized("a", "b", 1)];
        assert_eq!(SynthesisWrites::replace_synthesized_edges(&base, &old, &["a.ts"]).unwrap(), SynthesisWrites::replace_synthesized_edges(&full, &old, &["a.ts"]).unwrap());
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        let new = [synthesized("b", "a", 2)];
        assert_eq!(SynthesisWrites::replace_synthesized_edges(&layer, &new, &["b.ts"]).unwrap(), SynthesisWrites::replace_synthesized_edges(&full, &new, &["b.ts"]).unwrap());
        compare_reads(&full, layer);
    }

    #[test]
    fn zit_three_deep_writes_match_one_full_store() {
        let p = pair("equality-three-deep");
        let nodes = [node("new", "new", "new.ts", 1)];
        let files = [file("new.ts", "new")];
        let batch = StoreBatch { nodes: &nodes, files: &files, ..Default::default() };
        assert_eq!(FileWrites::write_batch(&p.layer, &batch).unwrap(), FileWrites::write_batch(&p.full, &batch).unwrap());
        let top = LayeredStore::create(&p._dir.join("top.db"), Box::new(p.layer)).unwrap();
        assert_eq!(FileWrites::delete_file_rows(&top, "new.ts").unwrap(), FileWrites::delete_file_rows(&p.full, "new.ts").unwrap());
        assert_eq!(FileWrites::delete_file_rows(&top, "a.ts").unwrap(), FileWrites::delete_file_rows(&p.full, "a.ts").unwrap());
        incoming_hidden_by_the_delete(&top);
        compare_reads(&p.full, top);
    }

    #[test]
    fn zit_overlay_and_base_rows_can_be_overridden_again() {
        let p = pair("equality-overlay-rows");
        let edges = [edge("b", "c", EdgeKind::Calls, Some(9))];
        let refs = [reference("b", "new.target", "b.ts")];
        let batch = StoreBatch { edges: &edges, references: &refs, ..Default::default() };
        assert_eq!(FileWrites::write_batch(&p.layer, &batch).unwrap(), FileWrites::write_batch(&p.full, &batch).unwrap());
        let keys = [EdgeKey::from(&edges[0]), EdgeKey::from(&edge("b", "a", EdgeKind::Calls, Some(1)))];
        assert_eq!(EdgeWrites::delete_edges_by_key(&p.layer, &keys, &causes(&keys, &["gamma", "alpha"])).unwrap(), EdgeWrites::delete_edges_by_key(&p.full, &keys, &causes(&keys, &["gamma", "alpha"])).unwrap());
        let keys = [ReferenceKey::from(&refs[0]), ReferenceKey::from(&reference("b", "missing.alpha", "b.ts"))];
        assert_eq!(ReferenceWrites::park_references_by_key(&p.layer, &keys, &causes(&keys, &["new.target", "missing.alpha"])).unwrap(), ReferenceWrites::park_references_by_key(&p.full, &keys, &causes(&keys, &["new.target", "missing.alpha"])).unwrap());
        compare_reads(&p.full, p.layer);
    }

    #[test]
    fn zit_repeating_base_overrides_matches_full_store() {
        let p = pair("equality-repeat-override");
        let key = EdgeKey::from(&edge("b", "a", EdgeKind::Calls, Some(1)));
        let reference = ReferenceKey::from(&reference("c", "missing.beta", "c.ts"));
        for _ in 0..2 {
            assert_eq!(EdgeWrites::delete_edges_by_key(&p.layer, &[key.clone()], &causes(&[key.clone()], &["alpha"])).unwrap(), EdgeWrites::delete_edges_by_key(&p.full, &[key.clone()], &causes(&[key.clone()], &["alpha"])).unwrap());
            assert_eq!(ReferenceWrites::park_references_by_key(&p.layer, &[reference.clone()], &causes(&[reference.clone()], &["missing.beta"])).unwrap(), ReferenceWrites::park_references_by_key(&p.full, &[reference.clone()], &causes(&[reference.clone()], &["missing.beta"])).unwrap());
        }
        compare_reads(&p.full, p.layer);
    }
}
