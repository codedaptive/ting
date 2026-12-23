// codechi:test rit
#[test]
fn nav_cli_command_gives_completeness() {
    use ::server_core::protocol::CliCommand;

    for (command, expected) in [
        ("callers", true),
        ("impact", true),
        ("callees", false),
        ("implementations", false),
        ("cycles", false),
        ("node", false),
        ("files", false),
        ("tests", false),
        ("query", false),
    ] {
        let request = serde_json::from_value(serde_json::json!({
            "command": command, "args": [], "launchDir": "/repo", "start": "/repo"
        })).unwrap();
        assert_eq!(super::NavCliCommand.gives_completeness(&request), expected, "{command}");
    }
}

pub(in crate::nav_commands) mod integration {
    use super::super::NavCliCommand;
    use ::cli_support::{GlyphChoice, UNICODE_GLYPHS};
    use ::server_core::projects::OpenProjects;
    use ::server_core::protocol::{CliCommand, CliCommandCall, CliCommandRequest};
    use ::shared::test_support::TempDir;
    use ::shared::Language;
    use ::tool_support::project::{open_indexed_project, open_indexed_project_in};
    use ::tool_support::project::test_project::TestProject;
    use serde_json::{json, Value};
    use std::path::Path;
    use std::sync::Arc;

    fn projects() -> Arc<OpenProjects> {
        Arc::new(OpenProjects::new(Arc::new(open_indexed_project), None).with_opener_in(Arc::new(
            |root: &Path, name: &str| open_indexed_project_in(root, Some(name)),
        )))
    }

    fn request(command: &str, args: &[&str], root: &Path, folder: Option<&str>, glyphs: Value) -> (i32, String, String) {
        request_with_projects(command, args, root, folder, glyphs, projects())
    }

    fn request_with_projects(
        command: &str, args: &[&str], root: &Path, folder: Option<&str>, glyphs: Value, projects: Arc<OpenProjects>,
    ) -> (i32, String, String) {
        let request = CliCommandRequest {
            command: command.to_string(),
            args: args.iter().map(|arg| (*arg).to_string()).collect(),
            launch_dir: root.to_path_buf(),
            start: root.to_path_buf(),
            start_is_root: false,
            folder: folder.map(str::to_string),
            glyphs,
            env: Default::default(),
            stdin: None,
        };
        let answer = NavCliCommand.answer(&CliCommandCall { deadline: server_core::deadline::Deadline::unbounded(), not_read_in_time: Vec::new(), request: &request, index_root: root.to_path_buf(), projects, layer_state: None, queue_place: None, rebuild_in_progress: false, fresh_sync: None, savings: None });
        (answer.exit_code, answer.stdout, answer.stderr)
    }

    /// `command args` answered by the server from the index at `root`, in Unicode glyphs: status, stdout, stderr.
    pub(in crate::nav_commands) fn serve(command: &str, args: &[&str], root: &Path) -> (i32, String, String) {
        request(command, args, root, None, serde_json::to_value(GlyphChoice::of(&UNICODE_GLYPHS)).unwrap())
    }

    #[test]
    fn zit_the_server_answers_from_the_index_root_and_says_what_stopped_it() {
        let project = TestProject::new("nav-cli-command", &[("src/a.ts", Language::Typescript, 2)], false);
        let none = TempDir::new("nav-cli-command-none");
        let ascii = json!({"unicode": false, "colors": false, "clackUnicode": false});
        for (command, args, root, glyphs, code, out, err) in [
            ("cycles", &[][..], project.root(), None, 0, "✓ No circular imports found\n", ""),
            ("cycles", &[][..], project.root(), Some(ascii), 0, "[OK] No circular imports found\n", ""),
            ("cycles", &["--bogus"][..], project.root(), None, 1, "", "error: unknown option '--bogus'\n"),
            // The object's first member is the listing from a settled read, complete or incomplete.
            ("files", &["--json"][..], project.root(), None, 0, "{\n  \"files\": [\n    {\n", ""),
            ("cycles", &[][..], none.path.as_path(), None, 1, "", "✗ cycles failed: Could not open the Ting database at "),
            ("callers", &["x"][..], project.root(), Some(json!("plain")), 1, "", "callers failed: the request's glyphs are not a glyph choice: "),
        ] {
            let (status, stdout, stderr) = match glyphs {
                Some(glyphs) => request(command, args, root, None, glyphs),
                None => serve(command, args, root),
            };
            assert_eq!(status, code, "{command} {args:?}: {stderr}");
            assert!(stdout.starts_with(out) && (out.is_empty() == stdout.is_empty()), "{command} {args:?}: {stdout}");
            assert!(stderr.starts_with(err) && (err.is_empty() == stderr.is_empty()), "{command} {args:?}: {stderr}");
        }
    }

    #[test]
    fn zit_qwmqmrxu_node_does_not_leave_a_graph_error_for_callers() {
        let project = TestProject::new("nav-cli-graph-error", &[("src/a.ts", Language::Typescript, 2)], false);
        let projects = projects();
        let handle = projects.open_in(project.root(), None).unwrap();
        // Seeded straight on the cached project, outside the seam, so the error is still pending when `node` runs.
        let cached = ::server_core::projects::project_as_any(handle.as_ref())
            .downcast_ref::<::tool_support::project::IndexedProject>()
            .unwrap();
        cached.graph().record_error(::store::StoreError::ReadOnly);
        let glyphs = serde_json::to_value(GlyphChoice::of(&UNICODE_GLYPHS)).unwrap();
        let (status, _, stderr) = request_with_projects(
            "node", &["--file", "src/a.ts", "--symbols-only", "--json"], project.root(), None, glyphs.clone(), projects.clone(),
        );
        assert_eq!(status, 0, "{stderr}");
        assert!(::tool_support::project::with_indexed_project(handle.as_ref(), |p| p.graph().take_error().is_none()).unwrap());
        let (status, _, stderr) = request_with_projects(
            "callers", &["src/a.ts#1"], project.root(), None, glyphs, projects,
        );
        assert_eq!(status, 0, "{stderr}");
        assert!(stderr.is_empty(), "{stderr}");
    }

    /// With the project's only index in `.custom`, a request naming `.custom` (spec rule 39) answers from it, and
    /// one naming no folder looks in the default folder, where there is none.
    #[test]
    fn zit_the_server_opens_the_index_in_the_requests_folder() {
        let project = TestProject::new("nav-cli-command-folder", &[("src/a.ts", Language::Typescript, 2)], false);
        std::fs::rename(project.root().join(::store::location::DEFAULT_INDEX_DIR), project.root().join(".custom")).unwrap();
        let unicode = serde_json::to_value(GlyphChoice::of(&UNICODE_GLYPHS)).unwrap();
        for (folder, code, out, err) in [
            (Some(".custom"), 0, "✓ No circular imports found\n", ""),
            (None, 1, "", "✗ cycles failed: Could not open the Ting database at "),
        ] {
            let (status, stdout, stderr) = request("cycles", &[], project.root(), folder, unicode.clone());
            assert_eq!(status, code, "{folder:?}: {stderr}");
            assert!(stdout.starts_with(out) && (out.is_empty() == stdout.is_empty()), "{folder:?}: {stdout}");
            assert!(stderr.starts_with(err) && (err.is_empty() == stderr.is_empty()), "{folder:?}: {stderr}");
        }
    }
}
