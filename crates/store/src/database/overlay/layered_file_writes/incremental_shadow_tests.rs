// codechi:test zit
mod integration {
    use std::collections::BTreeSet;
    use std::hash::Hash;
    use std::sync::atomic::Ordering;

    use crate::layer_file::{LayerFileReads, OverrideCause, ReferenceOverride};
    use crate::HideCauses;

    use super::super::super::overlay_fixture_tests::fixture;
    use super::super::super::shadowed_reads::ShadowedReads;
    use crate::database::layered::FileWrites;
    use crate::database::test_store::{edge, file, node, reference, writer};
    use crate::{EdgeKey, EdgeWrites, ReferenceKey, ReferenceWrites, SynthesisWrites};
    use shared::EdgeKind;
    use crate::{LayeredStore, StoreBatch};

    fn causes<K: Eq + Hash>(key: K, name: &str) -> HideCauses<K> {
        HideCauses::from([(key, BTreeSet::from([OverrideCause::Name(name.into())]))])
    }

    fn assert_same(got: &ShadowedReads, want: &ShadowedReads) {
        assert_eq!(got.paths, want.paths);
        assert_eq!(got.stat_paths, want.stat_paths);
        assert_eq!(got.node_ids, want.node_ids);
        assert_eq!(got.layer_by_base, want.layer_by_base);
        assert_eq!(got.base_by_layer, want.base_by_layer);
        assert_eq!(got.replaced_ids, want.replaced_ids);
        assert_eq!(got.edge_overrides, want.edge_overrides);
        assert_eq!(got.reference_overrides, want.reference_overrides);
        assert_eq!(got.in_place, want.in_place);
        assert_eq!(got.in_place_by_base, want.in_place_by_base);
        for (key, group) in &want.base_groups {
            assert_eq!(got.base_groups.get(key), Some(group), "{key:?}");
        }
        let ids = |rows: &[shared::Node]| {
            let mut result: Vec<_> = rows.iter().map(|row| (row.id.clone(), row.file_path.clone())).collect();
            result.sort();
            result
        };
        assert_eq!(ids(&got.nodes), ids(&want.nodes));
        assert_eq!(ids(&got.replaced), ids(&want.replaced));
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
        assert_eq!(layer.stored_hidden_totals().unwrap(), Some(layer.full_hidden_totals().unwrap()), "{operation} totals");
        assert_same(&got, &layer.unpinned_shadow().unwrap());
    }

    #[test]
    fn incremental_shadow_patches_while_a_reader_holds_the_prior_view() {
        let f = fixture("incremental-shadow-reader");
        let held = f.layer.shadowed_reads().unwrap();
        let key = ReferenceKey::from(&reference("b2", "keep", "b.ts"));
        check_write(&f.layer, "park with reader", || {
            assert_eq!(f.layer.park_references_by_key(std::slice::from_ref(&key), &causes(key.clone(), "keep")).unwrap(), 1);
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
                assert_eq!(layer.layered_park_references(std::slice::from_ref(row), &causes(row.row_id.unwrap(), &row.reference_name)).unwrap(), 1);
            });
            check_write(&layer, "requeue", || {
                assert_eq!(layer.requeue_parked_references(None).unwrap(), 1);
            });
            check_write(&layer, "delete row", || {
                assert_eq!(layer.layered_delete_references_by_row_id(&[row.row_id.unwrap()], &causes(row.row_id.unwrap(), &row.reference_name)).unwrap(), 1);
            });
            let resolved = edge("b", "a", EdgeKind::Calls, original.line);
            check_write(&layer, "persist", || {
                layer.layered_persist_resolve_batch(std::slice::from_ref(&resolved), &[], &[], &HideCauses::new()).unwrap();
            });
            check_write(&layer, "delete edge", || {
                assert_eq!(layer.delete_edges_by_key(&[EdgeKey::from(&resolved)], &HideCauses::new()).unwrap(), 1);
            });
            let new = reference("b", &row.reference_name, "b.ts");
            check_write(&layer, "replace edge", || {
                assert_eq!(layer.replace_edges_by_key_with_references(
                    &[EdgeKey::from(original)], std::slice::from_ref(&new), &causes(EdgeKey::from(original), &row.reference_name),
                ).unwrap(), 1);
            });
            check_write(&layer, "park key", || {
                assert_eq!(layer.park_references_by_key(&[ReferenceKey::from(&new)], &HideCauses::new()).unwrap(), 1);
            });
            check_write(&layer, "delete key", || {
                assert_eq!(layer.delete_references_by_key(&[ReferenceKey::from(&new)], &HideCauses::new()).unwrap(), 1);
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
    fn incremental_shadow_patches_uncopied_groups_by_row_id() {
        let (dir, base) = writer("incremental-shadow-first-copy");
        let references: Vec<_> = ["batch", "park", "delete"]
            .into_iter()
            .flat_map(|name| vec![reference("a", name, "a.ts"); 3])
            .collect();
        base.write_batch(&StoreBatch {
            nodes: &[node("a", "alpha", "a.ts", 1)],
            references: &references,
            ..Default::default()
        }).unwrap();
        let pending = base.pending_references_after(0, 9, None).unwrap();
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        layer.shadowed_reads().unwrap();
        check_write(&layer, "resolve and park siblings", || {
            let report = layer.layered_persist_resolve_batch(&[], &[1], &pending[1..2], &causes(1, "batch")).unwrap();
            assert_eq!((report.deleted, report.parked), (1, 1));
        });
        check_write(&layer, "park uncopied", || {
            assert_eq!(layer.layered_park_references(&pending[3..4], &causes(pending[3].row_id.unwrap(), "park")).unwrap(), 1);
        });
        check_write(&layer, "delete uncopied", || {
            assert_eq!(layer.layered_delete_references_by_row_id(&[8], &causes(8, "delete")).unwrap(), 1);
        });
    }

    #[test]
    fn incremental_shadow_preserves_surviving_copies_across_exact_writes() {
        let (dir, base) = writer("incremental-shadow-exact");
        let copied = reference("a", "copied", "a.ts");
        let edges = [edge("a", "b", EdgeKind::Calls, Some(1)), edge("a", "b", EdgeKind::Calls, Some(2))];
        base.write_batch(&StoreBatch {
            files: &[file("a.ts", "a"), file("b.ts", "b")],
            nodes: &[node("a", "alpha", "a.ts", 1), node("b", "beta", "b.ts", 1)],
            references: &[copied.clone(), copied.clone(), copied],
            edges: &edges,
        }).unwrap();
        let pending = base.pending_references_after(0, 3, None).unwrap();
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        layer.shadowed_reads().unwrap();
        check_write(&layer, "replace edge", || {
            assert_eq!(layer.replace_edges_by_key_with_references(
                &[EdgeKey::from(&edges[0])], &[reference("b", "own", "b.ts")], &causes(EdgeKey::from(&edges[0]), "own"),
            ).unwrap(), 1);
        });
        let own = layer.own_pending_references_after(0, 1, None).unwrap()[0].row_id.unwrap();
        check_write(&layer, "park", || {
            assert_eq!(layer.layered_park_references(&pending, &pending.iter().map(|row| (row.row_id.unwrap(), BTreeSet::from([OverrideCause::Name("copied".into())]))).collect()).unwrap(), 3);
        });
        check_write(&layer, "requeue", || {
            assert_eq!(layer.requeue_parked_references(None).unwrap(), 3);
        });
        for (name, id, remaining) in [("own", own, 3), ("copy", pending[1].row_id.unwrap(), 2)] {
            check_write(&layer, name, || {
                assert_eq!(layer.layered_persist_resolve_batch(&[], &[id], &[], &causes(id, name)).unwrap().deleted, 1);
            });
            assert_eq!(layer.shadowed_reads().unwrap().in_place.len(), remaining, "{name}");
        }
        check_write(&layer, "delete copy", || {
            assert_eq!(layer.layered_delete_references_by_row_id(&[pending[0].row_id.unwrap()], &causes(pending[0].row_id.unwrap(), "copied")).unwrap(), 1);
        });
        check_write(&layer, "delete base edge", || {
            assert_eq!(layer.delete_edges_by_key(&[EdgeKey::from(&edges[1])], &causes(EdgeKey::from(&edges[1]), "copied")).unwrap(), 1);
        });
        check_write(&layer, "metadata only", || {
            layer.write_batch_with_metadata(&StoreBatch::default(), &[("last", "done")], 1).unwrap();
        });
        assert_eq!(layer.shadowed_reads().unwrap().in_place.len(), 1);
        check_write(&layer, "hide source", || {
            layer.write_batch(&StoreBatch { files: &[file("a.ts", "changed")], ..Default::default() }).unwrap();
        });
        assert!(layer.shadowed_reads().unwrap().in_place.is_empty());
    }

    #[test]
    fn incremental_shadow_merges_successive_parked_copies() {
        use std::collections::HashMap;

        let (dir, base) = writer("incremental-shadow-append");
        let first = reference("a", "first", "a.ts");
        let second = reference("a", "second", "a.ts");
        base.write_batch(&StoreBatch {
            nodes: &[node("a", "alpha", "a.ts", 1)],
            references: &[first.clone(), second.clone(), first.clone()],
            ..Default::default()
        }).unwrap();
        base.park_references_by_key(&[ReferenceKey::from(&first), ReferenceKey::from(&second)], &HideCauses::new()).unwrap();
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        layer.shadowed_reads().unwrap();
        for (name, pairs) in [
            ("first", HashMap::from([(1, 1), (2, 3)])),
            ("second", HashMap::from([(1, 1), (2, 3), (3, 2)])),
        ] {
            let builds = layer.shadow_builds.load(Ordering::Relaxed);
            assert!(!layer.copy_parked_base_references(|row| row.reference_name == name, |_| BTreeSet::from([OverrideCause::Name(name.into())]), None).unwrap());
            let got = layer.shadowed_reads().unwrap();
            assert_eq!(layer.shadow_builds.load(Ordering::Relaxed), builds, "{name} rebuilt the shadow");
            assert_eq!(got.in_place, pairs, "{name}");
            let fresh = layer.unpinned_shadow().unwrap();
            assert_eq!(got.base_groups, fresh.base_groups);
            assert_same(&got, &fresh);
        }
    }

    #[test]
    fn incremental_shadow_patches_only_completed_batches_on_stop() {
        use std::collections::HashSet;

        use super::super::super::copy_base_references::copy_base_references;
        use super::super::super::visible_base_key_rows::visible_base_key_rows;

        let (dir, base) = writer("incremental-shadow-partial-copy");
        let first = reference("a", "first", "a.ts");
        let second = reference("a", "second", "a.ts");
        base.write_batch(&StoreBatch {
            nodes: &[node("a", "alpha", "a.ts", 1)],
            references: &[first.clone(), second.clone()],
            ..Default::default()
        }).unwrap();
        base.park_references_by_key(&[ReferenceKey::from(&first), ReferenceKey::from(&second)], &HideCauses::new()).unwrap();
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        layer.shadowed_reads().unwrap();

        let first_key = ReferenceKey::from(&first);
        let second_key = ReferenceKey::from(&second);
        let keys = HashSet::from([first_key.clone(), second_key.clone()]);
        let shadow = layer.write_shadow().unwrap();
        let copies = visible_base_key_rows(&*layer.base, &shadow, &keys, None).unwrap().value;
        let first_rows: Vec<_> = copies.into_iter().filter(|row| ReferenceKey::from(row) == first_key).collect();
        drop(shadow);
        let builds = layer.shadow_builds.load(Ordering::Relaxed);
        layer.write_copying_references(|rows| {
            copy_base_references(rows, &first_rows, |_| true, |_| BTreeSet::from([OverrideCause::Name("first".into())]))?;
            Ok(((), HashSet::from([first_key.clone()])))
        }).unwrap();

        let got = layer.shadowed_reads().unwrap();
        assert_eq!(layer.shadow_builds.load(Ordering::Relaxed), builds);
        assert!(got.reference_overrides.contains(&first_key));
        assert!(!got.reference_overrides.contains(&second_key));
        assert_eq!(layer.reference_overrides().unwrap(), [ReferenceOverride {
            hidden: first_key,
            causes: BTreeSet::from([OverrideCause::Name("first".into())]),
        }]);
        assert_eq!(got.in_place.len(), 1);
        assert!(!got.base_groups.contains_key(&second_key));
        let fresh = layer.unpinned_shadow().unwrap();
        assert_eq!(got.base_groups, fresh.base_groups);
        assert_same(&got, &fresh);
    }

    #[test]
    fn copying_requeue_stop_keeps_causes_on_completed_batches() {
        use std::sync::atomic::AtomicBool;
        use crate::database::query::text_in_chunks::IN_CHUNK;

        let (dir, base) = writer("copying-requeue-stop-causes");
        let first = reference("a", "first", "a.ts");
        let second = reference("a", "second", "a.ts");
        let mut references = vec![first.clone(); IN_CHUNK];
        references.push(second.clone());
        base.write_batch(&StoreBatch {
            nodes: &[node("a", "alpha", "a.ts", 1)],
            references: &references,
            ..Default::default()
        }).unwrap();
        base.park_references_by_key(&[ReferenceKey::from(&first), ReferenceKey::from(&second)], &HideCauses::new()).unwrap();
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        let stop = AtomicBool::new(false);
        let stopped = layer.copy_parked_base_references(
            |_| true,
            |key| {
                stop.store(true, Ordering::SeqCst);
                BTreeSet::from([OverrideCause::Name(key.reference_name.clone())])
            },
            Some(&stop),
        ).unwrap();
        assert!(stopped);
        assert_eq!(layer.reference_overrides().unwrap(), [ReferenceOverride {
            hidden: ReferenceKey::from(&first),
            causes: BTreeSet::from([OverrideCause::Name("first".into())]),
        }]);
        let shadow = layer.shadowed_reads().unwrap();
        assert_eq!(shadow.in_place.len(), IN_CHUNK);
        assert!(!shadow.reference_overrides.contains(&ReferenceKey::from(&second)));
        assert!(!shadow.base_groups.contains_key(&ReferenceKey::from(&second)));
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
        base.park_references_by_key(&[ReferenceKey::from(&parked)], &HideCauses::new()).unwrap();
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        layer.shadowed_reads().unwrap();
        check_write(&layer, "copy and requeue", || {
            assert_eq!(layer.requeue_parked_references(Some(&["missing"])).unwrap(), 1);
        });
    }
}
