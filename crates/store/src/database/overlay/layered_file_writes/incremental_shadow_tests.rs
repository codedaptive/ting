// codechi:test zit
mod integration {
    use std::collections::{BTreeSet, HashSet};
    use std::sync::atomic::Ordering;

    use super::super::patched_shadow::patched_shadow;
    use super::super::super::hide_base_edge::hide_base_edge;
    use super::super::super::hide_base_reference::hide_base_reference;
    use super::super::super::overlay_fixture_tests::fixture;
    use super::super::super::written_keys::WrittenKeys;
    use super::super::super::shadowed_reads::ShadowedReads;
    use crate::database::layered::FileWrites;
    use crate::database::test_store::{edge, file, node, reference, writer};
    use crate::{EdgeKey, EdgeWrites, ReferenceKey, ReferenceReads, ReferenceWrites, SynthesisWrites};
    use shared::EdgeKind;
    use crate::{LayeredStore, StoreBatch};

    fn assert_same(got: &ShadowedReads, want: &ShadowedReads) {
        assert_eq!(got.paths, want.paths);
        assert_eq!(got.stat_paths, want.stat_paths);
        assert_eq!(got.node_ids, want.node_ids);
        assert_eq!(got.replaced_ids, want.replaced_ids);
        assert_eq!(got.edge_overrides, want.edge_overrides);
        assert_eq!(got.reference_overrides, want.reference_overrides);
        assert_eq!(got.in_place, want.in_place);
        let ids = |rows: &[shared::Node]| {
            let mut result: Vec<_> = rows.iter().map(|row| (row.id.clone(), row.file_path.clone())).collect();
            result.sort();
            result
        };
        assert_eq!(ids(&got.nodes), ids(&want.nodes));
        assert_eq!(ids(&got.replaced), ids(&want.replaced));
    }

    #[test]
    fn patched_shadow_reads_only_the_written_keys() {
        for (case, written_edge, full, expect_edge, expect_reference) in [
            ("edge", true, false, true, false),
            ("empty", false, false, false, false),
            ("full", false, true, true, true),
        ] {
            let (dir, base) = writer(case);
            let edge_row = edge("a", "b", EdgeKind::Calls, Some(1));
            let reference_row = reference("a", "target", "a.ts");
            let edge_key = EdgeKey::from(&edge_row);
            let reference_key = ReferenceKey::from(&reference_row);
            base.write_batch(&StoreBatch {
                nodes: &[node("a", "a", "a.ts", 1), node("b", "b", "b.ts", 1)],
                files: &[file("a.ts", "a"), file("b.ts", "b")],
                edges: &[edge_row],
                references: &[reference_row],
            }).unwrap();
            let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
            let before = layer.unpinned_shadow().unwrap();
            layer.overlay.write_transaction(|rows| {
                hide_base_edge(rows, &edge_key)?;
                hide_base_reference(rows, &reference_key)?;
                Ok(())
            }).unwrap();
            let mut keys = WrittenKeys::default();
            if written_edge {
                keys.edge_keys.insert(edge_key.clone());
            }
            let got = patched_shadow(
                &layer.overlay, layer.base.as_ref(), before, &BTreeSet::new(), HashSet::new(),
                (!full).then_some(keys),
            ).unwrap();
            assert_eq!(got.edge_overrides.contains(&edge_key), expect_edge, "{case}");
            assert_eq!(got.reference_overrides.contains(&reference_key), expect_reference, "{case}");
            if full {
                assert_same(&got, &layer.unpinned_shadow().unwrap());
            }
        }
    }

    #[test]
    fn incremental_shadow_patches_in_place_without_cloning() {
        let (dir, base) = writer("incremental-shadow-no-clone");
        let nodes: Vec<_> = (0..500)
            .map(|line| node(&format!("base-{line}"), &format!("name-{line}"), "big.ts", line))
            .collect();
        base.write_batch(&StoreBatch { nodes: &nodes, files: &[file("big.ts", "base")], ..Default::default() }).unwrap();
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        layer.write_batch(&StoreBatch { files: &[file("big.ts", "changed")], ..Default::default() }).unwrap();
        assert_eq!(layer.shadowed_reads().unwrap().nodes.len(), 500);

        for (operation, content) in [("write_batch", "first"), ("replace_file_rows", "second"), ("delete_file_rows", "")] {
            let before = layer.shadowed_reads().unwrap().nodes.as_ptr();
            let files = [file("x.ts", content)];
            let nodes = [node(content, content, "x.ts", 1)];
            let batch = StoreBatch { files: &files, nodes: &nodes, ..Default::default() };
            let builds = layer.shadow_builds.load(Ordering::Relaxed);
            match operation {
                "write_batch" => { layer.write_batch(&batch).unwrap(); }
                "replace_file_rows" => { layer.replace_file_rows(&["x.ts"], &batch).unwrap(); }
                "delete_file_rows" => { layer.delete_file_rows("x.ts").unwrap(); }
                _ => unreachable!(),
            }
            let got = layer.shadowed_reads().unwrap();
            assert_eq!(layer.shadow_builds.load(Ordering::Relaxed), builds, "{operation} rebuilt the shadow");
            assert_eq!(got.nodes.as_ptr(), before, "{operation} copied the shadow");
            assert_same(&got, &layer.unpinned_shadow().unwrap());
        }
    }

    #[test]
    fn incremental_shadow_recomputes_in_place_on_a_touched_override() {
        let f = fixture("incremental-shadow-in-place-override");
        assert!(!f.layer.shadowed_reads().unwrap().in_place.is_empty());
        let builds = f.layer.shadow_builds.load(Ordering::Relaxed);
        f.layer.write_batch(&StoreBatch { files: &[file("b.ts", "changed")], ..Default::default() }).unwrap();
        let got = f.layer.shadowed_reads().unwrap();
        assert_eq!(f.layer.shadow_builds.load(Ordering::Relaxed), builds, "write_batch rebuilt the shadow");
        assert!(got.in_place.is_empty());
        assert_same(&got, &f.layer.unpinned_shadow().unwrap());
    }

    #[test]
    fn incremental_shadow_builds_once_across_file_writes() {
        let f = fixture("incremental-shadow-writes");
        let before = f.layer.shadow_builds.load(Ordering::Relaxed);
        f.layer.shadowed_reads().unwrap();
        let cases = [
            ("add", "one.ts", "one"),
            ("add", "two.ts", "two"),
            ("replace", "one.ts", "one-new"),
            ("add", "three.ts", "three"),
            ("delete", "two.ts", ""),
            ("add", "four.ts", "four"),
            ("add", "b.ts", "base"),
            ("add", "four.ts", "base"),
            ("delete", "b.ts", ""),
            ("add", "b.ts", "base"),
        ];
        for (operation, path, id) in cases {
            let files = [file(path, id)];
            let nodes = [node(id, id, path, 1)];
            let batch = StoreBatch { files: &files, nodes: &nodes, ..Default::default() };
            match operation {
                "add" => { f.layer.write_batch(&batch).unwrap(); }
                "replace" => { f.layer.replace_file_rows(&[path], &batch).unwrap(); }
                "delete" => { f.layer.delete_file_rows(path).unwrap(); }
                _ => unreachable!(),
            }
            let got = f.layer.shadowed_reads().unwrap();
            assert_same(&got, &f.layer.unpinned_shadow().unwrap());
        }
        let builds = f.layer.shadow_builds.load(Ordering::Relaxed) - before - cases.len();
        assert_eq!(builds, 1, "file writes must not rebuild the warmed shadow");
    }

    #[test]
    fn incremental_shadow_keeps_base_rows_hidden() {
        let f = fixture("incremental-shadow-hidden");
        f.layer.write_batch(&StoreBatch { files: &[file("b.ts", "changed")], ..Default::default() }).unwrap();
        f.layer.shadowed_reads().unwrap();
        for (path, id) in [("one.ts", "one"), ("two.ts", "two"), ("three.ts", "three")] {
            let files = [file(path, id)];
            let nodes = [node(id, id, path, 1)];
            f.layer.write_batch(&StoreBatch { files: &files, nodes: &nodes, ..Default::default() }).unwrap();
            let got = f.layer.shadowed_reads().unwrap();
            assert!(got.hides_content("b.ts"), "{path}");
            assert!(got.hides_node("b1"), "{path}");
            assert_same(&got, &f.layer.unpinned_shadow().unwrap());
        }
    }

    #[test]
    fn incremental_shadow_unhides_removed_rows_and_handles_stat_replacement() {
        let f = fixture("incremental-shadow-removal");
        f.layer.shadowed_reads().unwrap();
        let files = [file("moved.ts", "moved")];
        let nodes = [node("b1", "moved", "moved.ts", 1)];
        f.layer.write_batch(&StoreBatch { files: &files, nodes: &nodes, ..Default::default() }).unwrap();
        let got = f.layer.shadowed_reads().unwrap();
        assert!(got.replaced_ids.contains("b1"));
        assert!(got.hides_node_row("b1"));
        assert_same(&got, &f.layer.unpinned_shadow().unwrap());
        f.layer.delete_file_rows("moved.ts").unwrap();
        let got = f.layer.shadowed_reads().unwrap();
        assert!(!got.replaced_ids.contains("b1"));
        assert!(!got.hides_node_row("b1"));
        assert_same(&got, &f.layer.unpinned_shadow().unwrap());

        f.layer.write_batch(&StoreBatch { files: &[file("new.ts", "new")], ..Default::default() }).unwrap();
        let got = f.layer.shadowed_reads().unwrap();
        assert!(got.paths.contains("new.ts"));
        assert_same(&got, &f.layer.unpinned_shadow().unwrap());
        f.layer.delete_file_rows("new.ts").unwrap();
        let got = f.layer.shadowed_reads().unwrap();
        assert_same(&got, &f.layer.unpinned_shadow().unwrap());

        f.layer.write_batch(&StoreBatch { files: &[file("b.ts", "base")], ..Default::default() }).unwrap();
        let got = f.layer.shadowed_reads().unwrap();
        assert!(got.stat_paths.contains("b.ts"));
        assert_same(&got, &f.layer.unpinned_shadow().unwrap());
        f.layer.replace_file_rows(&["b.ts"], &StoreBatch { files: &[file("b.ts", "changed")], ..Default::default() }).unwrap();
        let got = f.layer.shadowed_reads().unwrap();
        assert!(!got.stat_paths.contains("b.ts"));
        assert!(got.hides_node("b1"));
        assert_same(&got, &f.layer.unpinned_shadow().unwrap());
    }

    #[test]
    fn incremental_shadow_drops_a_replaced_row_at_a_touched_path() {
        let f = fixture("incremental-shadow-replaced-touched");
        let files = [file("moved.ts", "moved")];
        let nodes = [node("b1", "moved", "moved.ts", 1)];
        f.layer.write_batch(&StoreBatch { files: &files, nodes: &nodes, ..Default::default() }).unwrap();
        assert!(f.layer.shadowed_reads().unwrap().replaced_ids.contains("b1"));
        f.layer.replace_file_rows(&["b.ts"], &StoreBatch { files: &[file("b.ts", "changed")], ..Default::default() }).unwrap();
        let got = f.layer.shadowed_reads().unwrap();
        assert!(!got.replaced_ids.contains("b1"));
        assert!(got.node_ids.contains("b1"));
        assert_same(&got, &f.layer.unpinned_shadow().unwrap());
    }

    fn check_write(layer: &LayeredStore, operation: &str, write: impl FnOnce()) {
        let builds = layer.shadow_builds.load(Ordering::Relaxed);
        write();
        let got = layer.shadowed_reads().unwrap();
        assert_eq!(layer.shadow_builds.load(Ordering::Relaxed), builds, "{operation} rebuilt the shadow");
        let totals = (layer.base.layer_depth() == 0).then(|| layer.full_hidden_totals().unwrap());
        assert_eq!(layer.stored_hidden_totals().unwrap(), totals, "{operation} totals");
        assert_same(&got, &layer.unpinned_shadow().unwrap());
    }

    #[test]
    fn incremental_shadow_patches_while_a_reader_holds_the_prior_view() {
        let f = fixture("incremental-shadow-reader");
        let held = f.layer.shadowed_reads().unwrap();
        let key = ReferenceKey::from(&reference("b2", "keep", "b.ts"));
        check_write(&f.layer, "park with reader", || {
            assert_eq!(f.layer.park_references_by_key(std::slice::from_ref(&key)).unwrap(), 1);
        });
        assert!(!held.reference_overrides.contains(&key));
        assert!(f.layer.shadowed_reads().unwrap().reference_overrides.contains(&key));
        check_write(&f.layer, "file after copies", || {
            f.layer.replace_file_rows(&["b.ts"], &StoreBatch::default()).unwrap();
        });
    }

    #[test]
    fn incremental_shadow_patches_reference_edge_and_batch_commits() {
        let (dir, base) = writer("incremental-shadow-commits");
        let references: Vec<_> = (0..10).map(|i| reference("a", &format!("call{i}"), "a.ts")).collect();
        let edges: Vec<_> = (0..10).map(|i| edge("a", "b", EdgeKind::Calls, Some(i + 1))).collect();
        base.write_batch(&StoreBatch {
            nodes: &[node("a", "alpha", "a.ts", 1), node("b", "beta", "b.ts", 1)],
            files: &[file("a.ts", "a"), file("b.ts", "b")],
            references: &references,
            edges: &edges,
        }).unwrap();
        let pending = base.pending_references_after(0, 10, None).unwrap();
        assert_eq!(pending.len(), 10);
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        layer.shadowed_reads().unwrap();
        for (row, original) in pending.iter().zip(&edges) {
            check_write(&layer, "park row", || {
                assert_eq!(layer.layered_park_references(std::slice::from_ref(row)).unwrap(), 1);
            });
            check_write(&layer, "requeue", || {
                assert_eq!(layer.requeue_parked_references(None).unwrap(), 1);
            });
            check_write(&layer, "delete row", || {
                assert_eq!(layer.layered_delete_references_by_row_id(&[row.row_id.unwrap()]).unwrap(), 1);
            });
            let resolved = edge("b", "a", EdgeKind::Calls, original.line);
            check_write(&layer, "persist", || {
                layer.layered_persist_resolve_batch(std::slice::from_ref(&resolved), &[], &[]).unwrap();
            });
            check_write(&layer, "delete edge", || {
                assert_eq!(layer.delete_edges_by_key(&[EdgeKey::from(&resolved)]).unwrap(), 1);
            });
            let new = reference("b", &row.reference_name, "b.ts");
            check_write(&layer, "replace edge", || {
                assert_eq!(layer.replace_edges_by_key_with_references(
                    &[EdgeKey::from(original)], std::slice::from_ref(&new),
                ).unwrap(), 1);
            });
            check_write(&layer, "park key", || {
                assert_eq!(layer.park_references_by_key(&[ReferenceKey::from(&new)]).unwrap(), 1);
            });
            check_write(&layer, "delete key", || {
                assert_eq!(layer.delete_references_by_key(&[ReferenceKey::from(&new)]).unwrap(), 1);
            });
            check_write(&layer, "metadata batch", || {
                let path = format!("{}.ts", row.reference_name);
                let files = [file(&path, "new")];
                let nodes = [node(&row.reference_name, "new", &path, 1)];
                let batch = StoreBatch { files: &files, nodes: &nodes, ..Default::default() };
                layer.write_batch_with_metadata(&batch, &[("last", &path)], 1).unwrap();
            });
            check_write(&layer, "synthesis", || {
                let mut made = edge("a", "b", EdgeKind::References, original.line);
                made.metadata = serde_json::json!({"synthesizedBy": "test"}).as_object().cloned();
                layer.replace_synthesized_edges(&[made], &["a.ts"]).unwrap();
            });
        }
    }

    #[test]
    fn incremental_shadow_patches_stacked_layer_reference_copies() {
        let (dir, base) = writer("incremental-shadow-stacked-copies");
        let refs = [reference("a", "park", "a.ts"), reference("a", "resolve", "a.ts"), reference("a", "file", "a.ts")];
        let edges = [edge("a", "b", EdgeKind::Calls, Some(1)), edge("a", "b", EdgeKind::Calls, Some(2))];
        base.write_batch(&StoreBatch {
            nodes: &[node("a", "a", "a.ts", 1), node("b", "b", "b.ts", 1)],
            files: &[file("a.ts", "a"), file("b.ts", "b")], references: &refs, edges: &edges,
        }).unwrap();
        let middle = LayeredStore::create(&dir.join("middle.db"), Box::new(base)).unwrap();
        let top = LayeredStore::create(&dir.join("top.db"), Box::new(middle)).unwrap();
        top.shadowed_reads().unwrap();
        check_write(&top, "park base key", || {
            assert_eq!(top.park_references_by_key(&[ReferenceKey::from(&refs[0])]).unwrap(), 1);
        });
        assert!(!top.shadowed_reads().unwrap().in_place.is_empty());
        check_write(&top, "requeue copied base", || {
            assert_eq!(top.requeue_parked_references(None).unwrap(), 1);
        });
        let row = top.pending_references_after(0, 10, None).unwrap().into_iter().find(|r| r.reference_name == "resolve").unwrap();
        check_write(&top, "resolve base row", || {
            let report = top.layered_persist_resolve_batch(&[], &[row.row_id.unwrap()], &[]).unwrap();
            assert_eq!(report.deleted, 1);
        });
        check_write(&top, "delete base edge", || {
            assert_eq!(top.delete_edges_by_key(&[EdgeKey::from(&edges[0])]).unwrap(), 1);
        });
        check_write(&top, "replace base edge", || {
            assert_eq!(top.replace_edges_by_key_with_references(&[EdgeKey::from(&edges[1])], &[reference("a", "new", "a.ts")]).unwrap(), 1);
        });
        check_write(&top, "file touching copied references", || {
            top.write_batch(&StoreBatch {
                nodes: &[node("a", "a", "a.ts", 2)], files: &[file("a.ts", "changed")], ..Default::default()
            }).unwrap();
        });
    }

    #[test]
    fn incremental_shadow_requeues_parked_base_copies_without_rebuilding_between_commits() {
        let (dir, base) = writer("incremental-shadow-requeue-base");
        let parked = reference("a", "missing", "a.ts");
        base.write_batch(&StoreBatch {
            nodes: &[node("a", "alpha", "a.ts", 1)],
            references: std::slice::from_ref(&parked),
            ..Default::default()
        }).unwrap();
        base.park_references_by_key(&[ReferenceKey::from(&parked)]).unwrap();
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        layer.shadowed_reads().unwrap();
        check_write(&layer, "copy and requeue", || {
            assert_eq!(layer.requeue_parked_references(None).unwrap(), 1);
        });
    }
}
