fn fixture(project: std::sync::Arc<dyn tool_protocol::ProjectHandle>) -> Box<dyn cli_hook_api::HookIndex<search_api::SegmentMatch>> {
    Box::new(cli_hook_fake::Engine { roots: vec![project.root().into()], ..Default::default() })
}

mod integration {
    use super::fixture;
    use cli_hook_api::HookEngine;
    use cli_host_engine::ServedHookEngine;
    use project_fake::{FakeProject, Table};
    use shared::test_support::TempDir;
    use std::sync::Arc;

    #[test]
    fn rit_open_of_an_unindexed_folder_is_none() {
        let tmp = TempDir::new("hook-engine-unindexed");
        let projects = Table::default();
        assert!(ServedHookEngine { index: fixture, projects: &projects, folder: None }.open(&tmp.path).is_none());
    }

    #[test]
    fn rit_open_reads_the_index_in_the_engines_folder() {
        let tmp = TempDir::new("hook-engine-folder");
        let mut projects = Table::default();
        projects.register(Some(".custom"), Arc::new(FakeProject::new(&tmp.path)));
        // (case, the engine's folder, opens)
        for (case, folder, opens) in [("custom folder", Some(".custom"), true), ("unset folder", None, false)] {
            let index = ServedHookEngine { index: fixture, projects: &projects, folder }.open(&tmp.path);
            assert_eq!(index.is_some(), opens, "{case}");
            if let Some(index) = index {
                index.close();
            }
        }
    }

    #[test]
    fn rit_rebuild_in_progress_reads_the_lock_in_the_engines_folder() {
        // (case, folder holding another live process's rebuild.pid, the engine's folder, expected)
        let rows = [
            ("custom held, custom asked", ".custom", Some(".custom"), true),
            ("custom held, unset asked", ".custom", None, false),
            ("default held, unset asked", graph_data::DEFAULT_INDEX_DIR, None, true),
            ("default held, custom asked", graph_data::DEFAULT_INDEX_DIR, Some(".custom"), false),
        ];
        for (case, held_in, folder, expected) in rows {
            let tmp = TempDir::new("hook-engine-rebuild");
            std::fs::create_dir_all(tmp.join(held_in)).unwrap();
            // pid 1 is a live process that is not this one.
            std::fs::write(tmp.join(held_in).join("rebuild.pid"), r#"{"pid":1,"mode":"rebuild","startedAt":1}"#).unwrap();
            let projects = Table::default();
            assert_eq!(ServedHookEngine { index: fixture, projects: &projects, folder }.rebuild_in_progress(&tmp.path), expected, "{case}");
        }
    }
}

#[test]
fn accepts_a_project_without_an_indexed_type() {
    use cli_host_engine::ServedHookEngine;
    use cli_hook_api::HookEngine;
    use std::path::Path;
    let engine = ServedHookEngine { index: fixture, projects: &project_fake::Table::at(Path::new("/repo")), folder: Some("other") };
    let index = engine.open(Path::new("/repo")).unwrap();
    assert!(!index.has_symbol("missing"));
    assert!(!index.segment_vocab_usable());
    assert!(engine.open(Path::new("/repo/closed")).is_none());
}

#[test]
fn project_access() {
    let root = std::path::Path::new("/repo");
    let projects = project_fake::Table::at(root);
    let engine = cli_host_engine::ServedHookEngine { index: fixture, projects: &projects, folder: None };
    cli_hook_api::contracts::engine(&engine, root);
}
