// codechi:test zit
mod integration {
    use std::sync::atomic::Ordering;

    use super::super::super::overlay_fixture_tests::fixture;
    use super::super::super::shadowed_reads::ShadowedReads;
    use crate::database::layered::FileWrites;
    use crate::database::test_store::{file, node, writer};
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
}
