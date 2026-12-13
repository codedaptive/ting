use super::*;

pub(super) fn cases(cases: &mut crate::Cases) {
    cases.check("zit_pin_then_register_over_base", move || {
        let (tree, main, wt) = registration_worktrees("registry-pinned-first-layer");
        let state = tree.root.join("state");
        let vcs = ::repo_state_git::GitVcs::default();
        index_base(&main, &vcs);
        register_project(&state, &wt, &RegisterOptions::default()).unwrap();
        ::builder_registry::pin_project(&state, &wt).unwrap();
        ::store_handle::Store::open_writer(&::store_location::database_path(&wt)).unwrap().close().unwrap();
        assert!(::store_location::database_path(&wt).is_file());
        assert_first_layer(&state, &wt, &main, ProjectKind::Overlay, &vcs);
        let record = ::builder_registry::registered_project_of(&state, &wt).unwrap();
        assert_ne!(record.flags & ::builder_registry::PROJECT_FLAG_PINNED, 0);
        assert_overlay_builds(&main, &wt, &vcs);
    });

    cases.check("zit_index_over_base_refuses_change_and_accepts_same_layer", move || {
        let (tree, main, wt) = registration_worktrees("registry-index-first-layer");
        crate::support::git(&main, &["worktree", "add", "-q", "--detach", "../wt2", "HEAD"]);
        let wt2 = std::fs::canonicalize(tree.root.join("wt2")).unwrap();
        let state = tree.root.join("state");
        let vcs = ::repo_state_git::GitVcs::default();
        let opts = RegisterOptions {
            kind: Some(ProjectKind::Index), base: Some(main.to_str().unwrap().into()), ..RegisterOptions::default()
        };
        ::builder_registry::register_project_over(&state, &wt, &opts, &vcs).unwrap();
        let layer = project_layer_of(&state, &wt).unwrap();
        assert_eq!(layer.root, wt.to_str().unwrap());
        assert_eq!(layer.kind, ProjectKind::Index);
        assert_eq!(layer.base, main.to_str().unwrap());
        let layer_file = layer_path(&state, wt.to_str().unwrap());
        let record_file = record_path(&state, wt.to_str().unwrap());
        let layer_before = std::fs::read(&layer_file).unwrap();
        let record_before = std::fs::read(&record_file).unwrap();
        for (kind, base) in [(ProjectKind::Index, &wt2), (ProjectKind::Overlay, &main)] {
            let change = RegisterOptions { kind: Some(kind), base: Some(base.to_str().unwrap().into()), ..RegisterOptions::default() };
            let error = ::builder_registry::register_project_over(&state, &wt, &change, &vcs).unwrap_err();
            assert_eq!(error.kind(), std::io::ErrorKind::InvalidInput);
            let message = error.to_string();
            assert!(message.contains(&format!("{} is registered as an index over {}", wt.display(), main.display())), "{message}");
            assert!(!message.contains("unregister"), "{message}");
            assert_eq!(std::fs::read(&layer_file).unwrap(), layer_before);
            assert_eq!(std::fs::read(&record_file).unwrap(), record_before);
        }
        ::builder_registry::register_project_over(&state, &wt, &opts, &vcs).unwrap();
        assert_eq!(std::fs::read(&layer_file).unwrap(), layer_before);
    });

    refused_overlay_change_cases(cases);

    unreadable_layer_cases(cases);

    refused_registration_cases(cases);

    copy_in_cases(cases);

    refused_base_cases(cases);
}
