use super::*;

pub(super) fn cases(cases: &mut crate::Cases) {
    cases.check("zit_scope_layer_edit_rebuilds_the_merged_view", move || {
        let vcs = GitVcs::default();
        let f = Fixture::new("layer-scope-edit", &vcs);
        let (layer, result) = f.catch_up(&vcs);
        assert!(result.unwrap().success);
        assert!(layer.file_by_path("out.rs").unwrap().is_some());
        assert!(layer.file_by_path("new.rs").unwrap().is_none());
        drop(layer);
        write(&f.folder, ".git/info/exclude", "out.rs\n");
        let (layer, result) = f.catch_up(&vcs);
        assert!(result.is_some_and(|r| r.success), "scope edit must rebuild the current layer");
        assert!(layer.file_by_path("out.rs").unwrap().is_none());
        assert!(layer.file_by_path("new.rs").unwrap().is_some());
        let cold = Store::open_writer(&f.tree.root.join("cold.db")).unwrap();
        assert!(index_repo(&f.folder, &cold, &options(&vcs), &mut NoSearchSink, &mut |_| {}, None).unwrap().success);
        assert_eq!(files(&layer), files(&cold));
    });

    cases.check("zit_scope_layer_ccting_json_edit_rebuilds_the_merged_view", move || {
        scope_file_edit_rebuilds_the_merged_view("layer-scope-config", PROJECT_CONFIG_FILENAME, r#"{"exclude":["out.rs"]}"#);
    });

    cases.check("zit_scope_layer_gitignore_edit_rebuilds_the_merged_view", move || {
        scope_file_edit_rebuilds_the_merged_view("layer-scope-gitignore", ".gitignore", "out.rs\n");
    });

    cases.check("zit_scope_stacked_layer_without_own_digest_rebuilds", move || {
        let vcs = GitVcs::default();
        let f = Fixture::new("layer-scope-stacked", &vcs);
        let (lower, result) = f.catch_up(&vcs);
        assert!(result.unwrap().success);
        let pin = lower.content_revision().unwrap().to_string();
        drop(lower);
        let lower_db = f.tree.root.join("layer.db");
        let upper_db = f.tree.root.join("upper.db");
        let lower_reader = || LayeredStore::open_reader(&lower_db, Box::new(Store::open_reader(f.base.path()).unwrap())).unwrap();
        let layer = LayeredStore::create(&upper_db, Box::new(lower_reader())).unwrap();
        mark_layer_current_without_digest(layer, &pin, &f.folder);
        let (upper, result) = catch_up_overlay(&upper_db, Box::new(lower_reader()), &vcs, &f.folder,
            false, &options(&vcs), &mut |_| {}, None).unwrap();
        assert!(result.is_some_and(|r| r.success), "missing own digest must rebuild the upper layer");
        drop(upper);
        let upper = LayeredStore::open_reader(&upper_db, Box::new(lower_reader())).unwrap();
        assert!(!upper.own_metadata("layer_scope_digest").unwrap().unwrap_or_default().is_empty());
    });

    cases.check("zit_scope_layer_absent_digest_rebuilds_once", move || {
        let vcs = GitVcs::default();
        let f = Fixture::new("layer-scope-absent", &vcs);
        let layer_db = f.tree.root.join("layer.db");
        let layer = LayeredStore::create(&layer_db, Box::new(Store::open_reader(f.base.path()).unwrap())).unwrap();
        mark_layer_current_without_digest(layer, &f.base.content_revision().unwrap().to_string(), &f.folder);
        let layer = LayeredStore::open_reader(&layer_db, Box::new(Store::open_reader(f.base.path()).unwrap())).unwrap();
        assert_eq!(layer.own_metadata("layer_scope_digest").unwrap(), None);
        drop(layer);
        let (layer, result) = f.catch_up(&vcs);
        assert!(result.is_some_and(|r| r.success), "absent digest must rebuild the current layer");
        assert!(!layer.metadata("layer_scope_digest").unwrap().unwrap_or_default().is_empty());
        drop(layer);
        let (_, result) = f.catch_up(&vcs);
        assert!(result.is_none(), "the recorded digest must make the layer current");
    });

    cases.check("zit_scope_layer_empty_digest_rebuilds_once", move || {
        let vcs = GitVcs::default();
        let f = Fixture::new("layer-scope-empty", &vcs);
        let (layer, result) = f.catch_up(&vcs);
        assert!(result.unwrap().success);
        layer.set_metadata("layer_scope_digest", "", 1_000).unwrap();
        drop(layer);
        let (layer, result) = f.catch_up(&vcs);
        assert!(result.is_some_and(|r| r.success), "empty digest must rebuild the current layer");
        assert!(!layer.metadata("layer_scope_digest").unwrap().unwrap_or_default().is_empty());
        drop(layer);
        let (_, result) = f.catch_up(&vcs);
        assert!(result.is_none(), "the recorded digest must make the layer current");
    });
}
