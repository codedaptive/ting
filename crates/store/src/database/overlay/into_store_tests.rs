// codechi:test rit
//! Longer than `into_store`'s code: the handle is the whole `Store` surface over a stack, so each test drives a group
//! of `Store` calls through it and checks the base file.

mod integration {
    use std::collections::BTreeSet;
    use std::hash::Hash;

    use shared::{Edge, EdgeKind, Language};

    use crate::database::test_store::{edge, file, node, reference, writer};
    use crate::test_dir::TestDir;
    use crate::layer_file::OverrideCause;
    use crate::{HideCauses, IndexCompletion, LayeredStore, Store, StoreBatch};

    fn causes<K: Eq + Hash>(key: K, name: &str) -> HideCauses<K> {
        HideCauses::from([(key, BTreeSet::from([OverrideCause::Name(name.into())]))])
    }

    fn base(label: &str) -> (TestDir, Store) {
        let (dir, base) = writer(label);
        let nodes = [node("a1", "alpha", "a.ts", 1), node("a2", "beta", "a.ts", 2)];
        let edges = [edge("a1", "a2", EdgeKind::Calls, Some(1))];
        let refs = [reference("a1", "missing", "a.ts")];
        base.write_batch(&StoreBatch {
            nodes: &nodes, edges: &edges, references: &refs, files: &[file("a.ts", "h1")],
        }).unwrap();
        (dir, base)
    }

    #[test]
    fn zit_handle_completion_folds_stack() {
        for (case, incomplete, expected) in [
            ("handle-complete", false, IndexCompletion::Complete),
            ("handle-incomplete", true, IndexCompletion::Incomplete),
        ] {
            let (dir, base) = writer(case);
            if incomplete {
                base.begin_index_job(1).unwrap();
            } else {
                base.set_metadata("write_count", "1", 1).unwrap();
            }
            let handle = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap().into_store();
            handle.set_metadata("write_count", "2", 1).unwrap();
            assert_eq!(handle.completion().unwrap(), expected, "{case}");
        }
    }

    #[test]
    fn zit_handle_reads_merge() {
        let (dir, base) = base("handle-reads");
        let handle = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap().into_store();
        let nodes = [node("b1", "gamma", "b.ts", 1)];
        handle.write_batch(&StoreBatch { nodes: &nodes, files: &[file("b.ts", "hb")], ..Default::default() }).unwrap();
        assert_eq!(handle.file_by_path("a.ts").unwrap(), Some(file("a.ts", "h1")));
        assert_eq!(handle.file_by_path("b.ts").unwrap(), Some(file("b.ts", "hb")));
        assert_eq!(handle.all_files().unwrap(), [file("a.ts", "h1"), file("b.ts", "hb")]);
        assert_eq!(handle.nodes_by_name("alpha").unwrap(), [node("a1", "alpha", "a.ts", 1)]);
        assert_eq!(handle.nodes_by_name("gamma").unwrap(), nodes);
        assert_eq!(handle.nodes_by_file("a.ts").unwrap(), [node("a1", "alpha", "a.ts", 1), node("a2", "beta", "a.ts", 2)]);
        assert_eq!(handle.nodes_by_file("b.ts").unwrap(), nodes);
        assert_eq!(handle.edges_out("a1", &[]).unwrap(), [edge("a1", "a2", EdgeKind::Calls, Some(1))]);
    }

    #[test]
    fn zit_handle_edges_into_and_nodes_by_ids_read_the_merged_view() {
        let (dir, base) = writer("handle-reattach");
        let nodes = [node("a1", "alpha", "a.ts", 1), node("b1", "beta", "b.ts", 1)];
        let incoming = [edge("a1", "b1", EdgeKind::Calls, Some(3))];
        base.write_batch(&StoreBatch {
            nodes: &nodes, edges: &incoming, files: &[file("a.ts", "ha"), file("b.ts", "hb")], ..Default::default()
        }).unwrap();
        let handle = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap().into_store();
        assert_eq!(handle.edges_into(&["b1"], &[]).unwrap(), incoming);
        let mut found = handle.nodes_by_ids(&["a1", "b1", "none"]).unwrap();
        found.sort_by(|x, y| x.id.cmp(&y.id));
        assert_eq!(found, nodes);

        let moved = node("b1", "beta", "b.ts", 5);
        handle.replace_file_rows(&["b.ts"], &StoreBatch {
            nodes: &[moved.clone()], files: &[file("b.ts", "hb2")], ..Default::default()
        }).unwrap();
        assert_eq!(handle.edges_into(&["b1"], &[]).unwrap(), incoming);
        let mut found = handle.nodes_by_ids(&["a1", "b1"]).unwrap();
        found.sort_by(|x, y| x.id.cmp(&y.id));
        assert_eq!(found, [node("a1", "alpha", "a.ts", 1), moved]);

        handle.write_batch(&StoreBatch { edges: &incoming, ..Default::default() }).unwrap();
        assert_eq!(handle.edges_into(&["b1"], &[]).unwrap(), incoming);
    }

    #[test]
    fn zit_handle_writes_land_only_in_overlay() {
        let (dir, base) = base("handle-writes");
        base.set_metadata("key", "base", 1).unwrap();
        base.clear_name_segment_vocab().unwrap();
        let base_path = base.path().to_path_buf();
        let overlay_path = dir.join("overlay.db");
        let handle = LayeredStore::create(&overlay_path, Box::new(base)).unwrap().into_store();
        assert!(handle.heal_segment_vocab_if_empty_before(|| Ok(())).unwrap());
        let healed = [("alpha".to_string(), "alpha".to_string()), ("beta".to_string(), "beta".to_string())];
        assert_eq!(handle.name_segment_vocab_after(None, 10).unwrap(), healed);
        handle.write_batch(&StoreBatch { nodes: &[node("b1", "gamma", "b.ts", 1)], files: &[file("b.ts", "hb")], ..Default::default() }).unwrap();
        handle.replace_file_rows(&["b.ts"], &StoreBatch { nodes: &[node("b2", "delta", "b.ts", 1)], files: &[file("b.ts", "hb2")], ..Default::default() }).unwrap();
        handle.delete_file_rows("a.ts").unwrap();
        handle.set_metadata("key", "overlay", 2).unwrap();
        handle.close().unwrap();

        let base = Store::open_reader(&base_path).unwrap();
        assert_eq!(base.all_files().unwrap(), [file("a.ts", "h1")]);
        assert_eq!(base.nodes_by_file("a.ts").unwrap(), [node("a1", "alpha", "a.ts", 1), node("a2", "beta", "a.ts", 2)]);
        assert_eq!(base.metadata("key").unwrap().as_deref(), Some("base"));
        assert!(base.name_segment_vocab_after(None, 10).unwrap().is_empty());
        drop(base);
        let handle = LayeredStore::open(&overlay_path, Box::new(Store::open_writer(&base_path).unwrap())).unwrap().into_store();
        assert_eq!(handle.all_files().unwrap(), [file("b.ts", "hb2")]);
        assert_eq!(handle.nodes_by_file("b.ts").unwrap(), [node("b2", "delta", "b.ts", 1)]);
        assert!(handle.nodes_by_file("a.ts").unwrap().is_empty());
        assert_eq!(handle.metadata("key").unwrap().as_deref(), Some("overlay"));
    }

    #[test]
    fn zit_handle_prune_keeps_names_the_merged_view_carries() {
        let (dir, base) = base("handle-prune");
        base.clear_name_segment_vocab().unwrap();
        let handle = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap().into_store();
        assert!(handle.heal_segment_vocab_if_empty_before(|| Ok(())).unwrap());
        handle.write_batch(&StoreBatch { nodes: &[node("b1", "gamma", "b.ts", 1)], files: &[file("b.ts", "hb")], ..Default::default() }).unwrap();
        handle.delete_file_rows("b.ts").unwrap();
        handle.prune_name_segment_vocab().unwrap();
        let kept = [("alpha".to_string(), "alpha".to_string()), ("beta".to_string(), "beta".to_string())];
        assert_eq!(handle.name_segment_vocab_after(None, 10).unwrap(), kept);
    }

    #[test]
    fn zit_same_hash_stat_row_keeps_base_rows() {
        for (label, hash, replace, expected_ids, expected_edges, expected_nodes) in [
            ("same", "h1", false, vec!["a1", "a2"], 1, 2),
            ("different", "h2", false, vec![], 0, 0),
            ("reshadow", "h1", true, vec!["new"], 0, 1),
        ] {
            let (dir, base) = base(label);
            let handle = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap().into_store();
            let mut stat = file("a.ts", hash);
            stat.size = 99;
            stat.modified_at = 100;
            stat.indexed_at = 101;
            handle.write_batch(&StoreBatch { files: &[stat.clone()], ..Default::default() }).unwrap();
            if replace {
                handle.replace_file_rows(&["a.ts"], &StoreBatch {
                    nodes: &[node("new", "newname", "a.ts", 1)], files: &[stat.clone()], ..Default::default()
                }).unwrap();
            }
            let ids: Vec<_> = handle.nodes_by_file("a.ts").unwrap().into_iter().map(|n| n.id).collect();
            assert_eq!(ids, expected_ids, "{label}");
            let edges = handle.edges_out("a1", &[]).unwrap();
            assert_eq!(edges.len(), expected_edges, "{label}");
            if label == "same" {
                assert_eq!(edges, [edge("a1", "a2", EdgeKind::Calls, Some(1))]);
            }
            let counts = handle.counts().unwrap();
            assert_eq!((counts.files, counts.nodes, counts.edges), (1, expected_nodes, expected_edges), "{label}");
            assert_eq!(handle.file_by_path("a.ts").unwrap(), Some(stat), "{label}");
        }
    }

    /// The eight row-id calls on the handle, each fed ids a handle read handed out: the base edge `a1 -> a2` and the
    /// base reference `missing` by their base ids, the overlay's own references and edge by their layered ids.
    #[test]
    fn zit_handle_row_id_calls_answer_without_writing_the_base() {
        let (dir, base) = base("handle-row-ids");
        let base_path = base.path().to_path_buf();
        let handle = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap().into_store();
        let base_edge = edge("a1", "a2", EdgeKind::Calls, Some(1));
        let by_name = handle.resolution_edges_by_target_name(&["beta"], 500, None).unwrap();
        assert_eq!(by_name.iter().map(|found| &found.edge).collect::<Vec<_>>(), [&base_edge]);
        let by_language = handle.resolution_edges_by_source_language(Language::Typescript).unwrap();
        assert_eq!(by_language, by_name);

        let requeued = [reference("a1", "beta", "a.ts"), reference("a1", "gamma", "a.ts")];
        assert_eq!(handle.replace_edges_with_references(&[by_name[0].edge_id], &requeued, &causes(by_name[0].edge_id, "beta")).unwrap(), 1);
        let pending = handle.pending_references_after(0, 10, None).unwrap();
        let named = |name: &str| pending.iter().find(|found| found.reference_name == name).unwrap().clone();
        assert_eq!(handle.park_references(&[named("missing")], &causes(named("missing").row_id.unwrap(), "missing")).unwrap(), 1);
        assert_eq!(handle.delete_references_by_row_id(&[named("gamma").row_id.unwrap()], &causes(named("gamma").row_id.unwrap(), "gamma")).unwrap(), 1);

        let ref_name = serde_json::Map::from_iter([("refName".to_string(), serde_json::Value::from("beta"))]);
        let resolved = Edge { metadata: Some(ref_name), ..base_edge.clone() };
        let report = handle.persist_resolve_batch(&[resolved.clone()], &[named("beta").row_id.unwrap()], &[], &causes(named("beta").row_id.unwrap(), "beta")).unwrap();
        assert_eq!((report.written.edges, report.deleted, report.parked), (1, 1, 0));
        let through = handle.resolution_edges_through("a.ts", &["beta"]).unwrap();
        assert_eq!(through.iter().map(|(found, file)| (&found.edge, file.as_str())).collect::<Vec<_>>(), [(&resolved, "a.ts")]);
        assert_eq!(handle.delete_edges_by_id(&[through[0].0.edge_id], &causes(through[0].0.edge_id, "beta")).unwrap(), 1);
        drop(handle);
        let base = Store::open_reader(&base_path).unwrap();
        let counts = base.counts().unwrap();
        assert_eq!((counts.edges, counts.pending_references), (1, 1));
        assert_eq!(base.edges_out("a1", &[]).unwrap(), [edge("a1", "a2", EdgeKind::Calls, Some(1))]);
    }

    #[test]
    fn zit_handle_metadata_overlay_wins() {
        let (dir, base) = base("handle-metadata");
        base.set_metadata("k1", "base1", 1).unwrap();
        base.set_metadata("k2", "base2", 1).unwrap();
        let base_path = base.path().to_path_buf();
        let handle = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap().into_store();
        assert_eq!(handle.metadata("k1").unwrap().as_deref(), Some("base1"));
        handle.set_metadata("k1", "over1", 2).unwrap();
        for (key, expected) in [("k1", Some("over1")), ("k2", Some("base2")), ("k3", None)] {
            assert_eq!(handle.metadata(key).unwrap().as_deref(), expected, "{key}");
        }
        drop(handle);
        assert_eq!(Store::open_reader(&base_path).unwrap().metadata("k1").unwrap().as_deref(), Some("base1"));
    }
}
