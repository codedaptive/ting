// codechi:test rit
mod integration {
    use super::super::status_cli_command::StatusCliCommand;
    use cli_support::{GlyphChoice, ASCII_GLYPHS};
    use index::{index_repo, IndexOptions, NoSearchSink};
    use server_core::projects::OpenProjects;
    use server_core::protocol::{CliCommand, CliCommandAnswer, CliCommandCall, CliCommandRequest};
    use shared::test_support::TempDir;
    use std::path::Path;
    use std::sync::Arc;
    use store::location::{database_path, database_path_in};
    use store::Store;
    use tool_support::project::{open_indexed_project, open_indexed_project_in};

    /// A project of one source file, indexed in its default index folder.
    fn indexed() -> TempDir {
        let dir = TempDir::new("status-cli-command");
        index_at(&dir, &database_path(&dir.path));
        dir
    }

    /// Indexes the one-source-file project in `dir` into the database at `db`.
    fn index_at(dir: &TempDir, db: &Path) {
        std::fs::create_dir(dir.path.join("src")).unwrap();
        std::fs::write(dir.path.join("src/app.ts"), "export const x = 1;\n").unwrap();
        let store = Store::open_writer(db).unwrap();
        let options = IndexOptions { threads: 1, ..IndexOptions::default() };
        assert!(index_repo(&dir.path, &store, &options, &mut NoSearchSink, &mut |_| {}, None).unwrap().success);
        store.close().unwrap();
    }

    /// Whether `stderr` is status's failure to open the database, in tool-support's wording.
    fn opens_no_database(stderr: &str) -> bool {
        stderr.starts_with("[ERR] Failed to get status: Could not open the Ting database at")
    }

    fn answer(root: &Path, args: &[&str]) -> CliCommandAnswer {
        answer_in(root, args, None)
    }

    fn answer_in(root: &Path, args: &[&str], folder: Option<&str>) -> CliCommandAnswer {
        answer_with_state(root, args, folder, None)
    }

    use server_core::protocol::LayerState;
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn answer_with_state(root: &Path, args: &[&str], folder: Option<&str>, layer_state: Option<LayerState>) -> CliCommandAnswer {
        let request = CliCommandRequest {
            command: "status".into(),
            args: args.iter().map(|arg| arg.to_string()).collect(),
            launch_dir: root.to_path_buf(),
            start: root.to_path_buf(),
            start_is_root: false,
            folder: folder.map(str::to_string),
            glyphs: serde_json::json!(GlyphChoice::of(&ASCII_GLYPHS)),
            env: Default::default(),
            stdin: None,
        };
        let hooks = Arc::new(AtomicUsize::new(0));
        let recorded = hooks.clone();
        let projects = OpenProjects::new(Arc::new(open_indexed_project), None)
            .with_opener_in(Arc::new(|root, name| open_indexed_project_in(root, Some(name))))
            .with_open_hook(Arc::new(move |_| { recorded.fetch_add(1, Ordering::SeqCst); }));
        let answer = StatusCliCommand.answer(&CliCommandCall {
            request: &request,
            index_root: root.to_path_buf(),
            projects: Arc::new(projects),
            layer_state,
            rebuild_in_progress: false,
            fresh_sync: None,
            savings: None,
        });
        assert_eq!(hooks.load(Ordering::SeqCst), 0);
        answer
    }

    #[test]
    fn status_reports_layer_build_without_catching_up() {
        use serde_json::{Value, json};
        use LayerState::*;
        assert!(StatusCliCommand.answers_without_builder());
        let index = indexed();
        let empty = TempDir::new("failed-first-build");
        let failed = Failed { message: "boom".into() };
        for (root, state, initialized, build) in [
            (&index.path, Queued, true, json!({"state":"queued"})),
            (&index.path, Running, true, json!({"state":"running"})),
            (&index.path, Built, true, json!({"state":"built"})),
            (&index.path, failed.clone(), true, json!({"state":"failed","message":"boom"})),
            (&empty.path, failed, false, json!({"state":"failed","message":"boom"})),
        ] {
            let json = answer_with_state(root, &["-j"], None, Some(state.clone()));
            assert_eq!(json.exit_code, 0, "{json:?}");
            let report: Value = serde_json::from_str(&json.stdout).unwrap();
            assert_eq!(report["initialized"], initialized);
            assert_eq!(report["layerBuild"], build);
            if matches!(state, Failed { .. }) {
                let text = answer_with_state(root, &[], None, Some(state));
                assert_eq!(text.exit_code, 0, "{text:?}");
                assert_eq!(text.stdout.contains("Not initialized"), !initialized);
                assert!(text.stdout.ends_with("[ERR] Layer build: failed: boom\n"));
            }
        }
    }

    #[test]
    fn zit_status_is_answered_from_the_index_root() {
        let dir = indexed();
        let root = dir.path.display().to_string();

        let text = answer(&dir.path, &[]);
        assert_eq!((text.exit_code, text.stderr.as_str()), (0, ""), "{text:?}");
        assert!(text.stdout.starts_with("\nTing Status\n\n"), "{text:?}");
        assert!(text.stdout.contains(&format!("Project: {root}\n")), "{text:?}");
        assert!(text.stdout.contains("Nodes by Kind:"), "{text:?}");

        let json = answer(&dir.path, &["-j"]);
        assert_eq!((json.exit_code, json.stderr.as_str()), (0, ""), "{json:?}");
        assert_eq!(json.stdout.lines().count(), 1, "{json:?}");
        let value: serde_json::Value = serde_json::from_str(&json.stdout).unwrap();
        assert_eq!(
            (&value["initialized"], &value["projectPath"], &value["fileCount"]),
            (&serde_json::json!(true), &serde_json::json!(root), &serde_json::json!(1)),
            "{value}"
        );
        assert!(!value["version"].as_str().unwrap().is_empty(), "{value}");
        assert_eq!(value["indexState"][0]["folder"], serde_json::json!(root), "{value}");
        assert_eq!(value["indexState"].as_array().map(Vec::len), Some(1), "{value}");
        let state = &value["indexState"][0];
        let revision = state["revision"].as_str().unwrap_or("no revision");
        let index_line = format!("Index: {revision} write {}", state["writes"]);
        assert_eq!(text.stdout.lines().last(), Some(index_line.as_str()), "{text:?}");

        let empty = TempDir::new("status-cli-command-empty");
        let missing = answer(&empty.path, &[]);
        assert_eq!((missing.exit_code, missing.stdout.as_str()), (1, ""), "{missing:?}");
        assert!(
            opens_no_database(&missing.stderr),
            "{missing:?}"
        );
    }

    #[test]
    fn zit_status_reads_the_index_in_the_requests_data_folder() {
        let dir = TempDir::new("status-cli-command-folder");
        index_at(&dir, &database_path_in(&dir.path, Some(".custom")));
        let root = dir.path.display().to_string();

        let json = answer_in(&dir.path, &["-j"], Some(".custom"));
        assert_eq!((json.exit_code, json.stderr.as_str()), (0, ""), "{json:?}");
        let value: serde_json::Value = serde_json::from_str(&json.stdout).unwrap();
        assert_eq!(
            (&value["indexPath"], &value["fileCount"]),
            (&serde_json::json!(format!("{root}/.custom")), &serde_json::json!(1)),
            "{value}"
        );

        let own = answer_in(&dir.path, &["-j"], None);
        assert_eq!((own.exit_code, own.stdout.as_str()), (1, ""), "{own:?}");
        assert!(opens_no_database(&own.stderr), "{own:?}");
    }
}
