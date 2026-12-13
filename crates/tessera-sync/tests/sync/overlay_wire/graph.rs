use super::*;

pub(super) fn cases(cases: &mut crate::Cases) {
    cases.check("zit_overlay_unresolved_references_match_a_fresh_index", move || {
        let f = Fixture::with_base_files("wire-unresolved", true, true, true, &[("m1.rs", "pub fn m1() {}\n")]);
        write(&f.worktree, "m1.rs", "pub fn m1() { f2(); }\n");
        write(&f.worktree, "added.rs", "pub fn added_caller() { g7(); }\n");
        git(&f.worktree, &["add", "-A"]);
        git(&f.worktree, &["commit", "-q", "-m", "unresolved calls"]);
        let vcs = GitVcs::default();
        let opts = IndexOptions { resolve: true, ..options(&vcs) };
        let (layer, result) = catch_up_overlay(&database_path(&f.worktree), f.base_reader(), &vcs, &f.worktree,
            false, &opts, &mut |_| {}, None).unwrap();
        assert!(result.unwrap().success);
        let full = Store::open_writer(&f._tree.root.join("full.db")).unwrap();
        assert!(index_repo(&f.worktree, &full, &opts, &mut NoSearchSink, &mut |_| {}, None).unwrap().success);

        let mut layer_rows = Vec::new();
        for (name, path) in [("f2", "m1.rs"), ("g7", "added.rs")] {
            let named = layer.failed_references_named(&[name]).unwrap();
            let full_name = layer.failed_references_with_full_name(&[name]).unwrap();
            let fresh_named = full.failed_references_named(&[name]).unwrap();
            let fresh_full_name = full.failed_references_with_full_name(&[name]).unwrap();
            for (read, rows) in [("layer named", &named), ("layer full-name", &full_name),
                ("fresh named", &fresh_named), ("fresh full-name", &fresh_full_name)] {
                assert_eq!(rows.len(), 1, "{name}: {read} site count");
                assert_eq!(rows[0].1.file_path, path, "{name}: {read} file");
                assert_eq!(rows[0].0.reference_name, name, "{name}: {read} reference name");
            }
            assert_eq!(reference_sites(&named), reference_sites(&fresh_named), "{name}: named sites");
            assert_eq!(reference_sites(&full_name), reference_sites(&fresh_full_name), "{name}: full-name sites");
            assert_eq!(reference_sites(&named), reference_sites(&full_name), "{name}: layer read sites");
            layer_rows.push((name, named, full_name));
        }
        // `unlinked_reference_sites` counts a site once only if both reads give it the same `row_id`.
        for (name, named, full_name) in layer_rows {
            assert!(named[0].0.row_id.is_some(), "{name}: layer named row id");
            assert_eq!(named[0].0.row_id, full_name[0].0.row_id, "{name}: layer named versus full-name row id");
        }
    });

    cases.check("zit_overlay_plus_base_equals_one_index_synced_with_the_same_changes", move || {
        let f = Fixture::with_calls("wire-equivalence", true, true, true);
        f.change_worktree();
        write(&f.worktree, "edit.rs", "use crate::keep::keep;\npub fn edited() { keep(); }\n");
        let vcs = GitVcs::default();
        let opts = IndexOptions { resolve: true, ..options(&vcs) };
        let (layer, result) = catch_up_overlay(&database_path(&f.worktree), f.base_reader(), &vcs, &f.worktree,
            false, &opts, &mut |_| {}, None).unwrap();
        assert!(result.unwrap().success);
        let full = Store::open_writer(&f._tree.root.join("full.db")).unwrap();
        assert!(index_repo(&f.worktree, &full, &opts, &mut NoSearchSink, &mut |_| {}, None).unwrap().success);
        let edited = full.nodes_by_file("edit.rs").unwrap().into_iter().find(|n| n.name == "edited").unwrap();
        let keep = full.nodes_by_file("keep.rs").unwrap().into_iter().find(|n| n.name == "keep").unwrap();
        assert!(full.edges_out_of(&[&edited.id], &[]).unwrap().iter()
            .any(|edge| edge.kind == EdgeKind::Calls && edge.target == keep.id));
        assert!(full.references_from(&keep.id, &[ReferenceKind::Edge(EdgeKind::Calls)]).unwrap().iter()
            .any(|reference| reference.reference_name == "dirty"));
        assert_eq!(files(&layer).iter().map(|f| f.0.as_str()).collect::<Vec<_>>(), ["add.rs", "dirty.rs", "edit.rs", "keep.rs", "src/lib.rs"]);
        assert_eq!(files(&layer), files(&full));
        let (layer_nodes, layer_edges, layer_references) = graph_rows(&layer);
        let (full_nodes, full_edges, full_references) = graph_rows(&full);
        assert_eq!(layer_nodes, full_nodes);
        assert_eq!(layer_edges, full_edges);
        assert_eq!(layer_references, full_references);
        assert_eq!(read_index_build_facts(&layer).unwrap(), read_index_build_facts(&full).unwrap());
    });
}
