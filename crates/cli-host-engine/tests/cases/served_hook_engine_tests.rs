// `ServedHookEngine` is the host lock's and the server table's index calls, so its tests run them for real on indexes
// in temp folders (rit_).
mod integration {
    use cli_host_injection::HookEngine;
    use cli_host_engine::ServedHookEngine;
    use index::{build_project_index, IndexOptions};
    use server_core::projects::OpenProjects;
    use shared::test_support::TempDir;
    use std::path::Path;
    use std::sync::Arc;
    use std::time::Duration;
    use store::location::database_path_in;
    use tool_support::project::{open_indexed_project, open_indexed_project_in};

    /// A temp folder holding `orders.ts`, indexed into the data folder `folder` (None: the default folder).
    fn indexed_in(tag: &str, folder: Option<&str>) -> TempDir {
        let tmp = TempDir::new(tag);
        std::fs::write(tmp.join("orders.ts"), "export class OrderStateMachine {}\n").unwrap();
        let options = IndexOptions { threads: 1, ..IndexOptions::default() };
        let db = database_path_in(&tmp.path, folder);
        let built = build_project_index(&tmp.path, &db, &options, Duration::ZERO, &mut |_| {}, None).unwrap();
        assert!(built.success, "{built:?}");
        tmp
    }

    fn table() -> OpenProjects {
        OpenProjects::new(Arc::new(open_indexed_project), None)
            .with_opener_in(Arc::new(|root: &Path, folder: &str| open_indexed_project_in(root, Some(folder))))
    }

    #[test]
    fn rit_open_of_an_unindexed_folder_is_none() {
        let tmp = TempDir::new("hook-engine-unindexed");
        let projects = table();
        assert!(ServedHookEngine { projects: &projects, folder: None }.open(&tmp.path).is_none());
    }

    #[test]
    fn rit_open_reads_the_index_in_the_engines_folder() {
        let tmp = indexed_in("hook-engine-folder", Some(".custom"));
        let projects = table();
        // (case, the engine's folder, opens)
        for (case, folder, opens) in [("custom folder", Some(".custom"), true), ("unset folder", None, false)] {
            let index = ServedHookEngine { projects: &projects, folder }.open(&tmp.path);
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
            ("default held, unset asked", ::store::location::DEFAULT_INDEX_DIR, None, true),
            ("default held, custom asked", ::store::location::DEFAULT_INDEX_DIR, Some(".custom"), false),
        ];
        for (case, held_in, folder, expected) in rows {
            let tmp = TempDir::new("hook-engine-rebuild");
            std::fs::create_dir_all(tmp.join(held_in)).unwrap();
            // pid 1 is a live process that is not this one.
            std::fs::write(tmp.join(held_in).join("rebuild.pid"), r#"{"pid":1,"mode":"rebuild","startedAt":1}"#).unwrap();
            let projects = table();
            assert_eq!(ServedHookEngine { projects: &projects, folder }.rebuild_in_progress(&tmp.path), expected, "{case}");
        }
    }
}

#[test]
fn accepts_a_project_without_an_indexed_type() {
    use cli_host_engine::ServedHookEngine;
    use cli_host_injection::HookEngine;
    use std::path::Path;
    let engine = ServedHookEngine { projects: &project_fake::Table::at(Path::new("/repo")), folder: Some("other") };
    let index = engine.open(Path::new("/repo")).unwrap();
    assert!(!index.has_symbol("missing"));
    assert!(!index.segment_vocab_usable());
    assert!(engine.open(Path::new("/repo/closed")).is_none());
}
