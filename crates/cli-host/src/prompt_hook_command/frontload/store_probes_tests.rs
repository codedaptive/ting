// codechi:test rit
// These tests run the store's index-location functions for real on indexes in temp folders (the rit_ tests).
mod integration {
    use super::super::frontload_plan::FrontloadPlan;
    use super::super::frontload_probes::FrontloadProbes;
    use super::super::plan_frontload::plan_frontload;
    use super::super::store_probes::StoreProbes;
    use shared::test_support::TempDir;
    use std::path::{Path, PathBuf};
    use store::location::{database_path, database_path_in};
    use store::Store;

    fn index(dir: &Path) {
        std::fs::create_dir_all(dir).unwrap();
        drop(Store::open_writer(&database_path(dir)).unwrap());
    }

    fn workspace(dir: &Path) {
        std::fs::write(dir.join("package.json"), "{}").unwrap();
    }

    fn probes(home: &TempDir) -> StoreProbes {
        StoreProbes { home: Some(home.path.clone()), folder: None }
    }

    fn plan(explore_root: Option<PathBuf>, nudge_projects: Vec<PathBuf>, via_sub_scan: bool) -> FrontloadPlan {
        FrontloadPlan { explore_root, nudge_projects, via_sub_scan }
    }

    #[test]
    fn rit_indexed_cwd_is_frontloaded() {
        let (root, home) = (TempDir::new("frontload-indexed"), TempDir::new("frontload-indexed-home"));
        index(&root.path);
        assert_eq!(plan_frontload(&root.path, "how does login work", &probes(&home)),
            plan(Some(root.path.clone()), vec![], false));
    }

    #[test]
    fn rit_nested_cwd_finds_the_indexed_ancestor() {
        let (root, home) = (TempDir::new("frontload-nested"), TempDir::new("frontload-nested-home"));
        index(&root.path);
        std::fs::create_dir_all(root.join("src/deep")).unwrap();
        assert_eq!(plan_frontload(&root.join("src/deep"), "trace the flow", &probes(&home)),
            plan(Some(root.path.clone()), vec![], false));
    }

    #[test]
    fn rit_single_subproject_under_a_workspace_root_is_frontloaded() {
        let (root, home) = (TempDir::new("frontload-single"), TempDir::new("frontload-single-home"));
        workspace(&root.path);
        index(&root.join("packages/api"));
        assert_eq!(plan_frontload(&root.path, "how does the request get handled", &probes(&home)),
            plan(Some(root.join("packages/api")), vec![], true));
    }

    #[test]
    fn rit_several_subprojects_with_a_path_match_frontload_it_and_nudge_the_other() {
        let (root, home) = (TempDir::new("frontload-match"), TempDir::new("frontload-match-home"));
        workspace(&root.path);
        index(&root.join("packages/api"));
        index(&root.join("packages/web"));
        assert_eq!(plan_frontload(&root.path, "in packages/api, how does the handler validate the token?", &probes(&home)),
            plan(Some(root.join("packages/api")), vec![root.join("packages/web")], true));
    }

    #[test]
    fn rit_several_subprojects_without_a_match_nudge_all() {
        let (root, home) = (TempDir::new("frontload-nomatch"), TempDir::new("frontload-nomatch-home"));
        workspace(&root.path);
        index(&root.join("packages/api"));
        index(&root.join("packages/web"));
        let mut got = plan_frontload(&root.path, "how does authentication work end to end?", &probes(&home));
        // The scan returns read_dir order, which the filesystem decides.
        got.nudge_projects.sort();
        assert_eq!(got, plan(None, vec![root.join("packages/api"), root.join("packages/web")], true));
    }

    #[test]
    fn rit_non_workspace_dir_gives_nothing() {
        let (root, home) = (TempDir::new("frontload-plain"), TempDir::new("frontload-plain-home"));
        index(&root.join("packages/api"));
        assert_eq!(plan_frontload(&root.path, "how does it work", &probes(&home)), plan(None, vec![], false));
    }

    #[test]
    fn rit_home_as_the_root_gives_no_subprojects() {
        let root = TempDir::new("frontload-home");
        workspace(&root.path);
        index(&root.join("packages/api"));
        let probes = probes(&root);
        assert_eq!(probes.find_indexed_subproject_roots(&root.path), Vec::<PathBuf>::new());
        assert_eq!(plan_frontload(&root.path, "how does the api work", &probes), plan(None, vec![], false));
    }

    #[test]
    fn rit_probes_read_only_the_requests_folder() {
        // (case, folder the index is in, folder the probes are given, initialized, subproject found)
        let rows = [
            ("custom index, custom asked", ".custom", Some(".custom"), true, true),
            ("custom index, unset asked", ".custom", None, false, false),
            ("default index, unset asked", ::store::location::DEFAULT_INDEX_DIR, None, true, true),
            ("default index, custom asked", ::store::location::DEFAULT_INDEX_DIR, Some(".custom"), false, false),
        ];
        for (case, held_in, asked, initialized, found) in rows {
            let (root, home) = (TempDir::new("frontload-folder"), TempDir::new("frontload-folder-home"));
            let api = root.join("packages/api");
            let db = database_path_in(&api, Some(held_in));
            std::fs::create_dir_all(db.parent().unwrap()).unwrap();
            drop(Store::open_writer(&db).unwrap());
            let probes = StoreProbes { home: Some(home.path.clone()), folder: asked.map(String::from) };
            assert_eq!(probes.is_initialized(&api), initialized, "{case}");
            let expected = if found { vec![api.clone()] } else { vec![] };
            assert_eq!(probes.find_indexed_subproject_roots(&root.path), expected, "{case}");
        }
    }
}
