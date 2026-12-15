//! Server-side parsing, index selection and sharing of the open project.

use cli_nav_server::NavCliCommand;
use cli_support_terminal::{GlyphChoice, UNICODE_GLYPHS};
use project_fake::{FakeProject, Table};
use tool_protocol::{CliCommand, CliCommandCall, CliCommandRequest, Projects};
use serde_json::{json, Value};
use std::path::Path;
use std::sync::Arc;

fn projects() -> Arc<Table> {
    let mut table = Table::default();
    let files = [project_fake::record("src/a.ts", shared_model::Language::Typescript, "", 0)];
    let rows = graph_data::StoreBatch { files: &files, ..Default::default() };
    for (root, folder) in [("/fixture", None), ("/custom", Some(".custom"))] {
        let mut project = FakeProject::with_rows(root, &rows).unwrap();
        project.put("src/a.ts", "");
        table.register(folder, Arc::new(project));
    }
    Arc::new(table)
}

/// `command args` answered from the index at `root` in the data folder `folder` (the request's raw
/// `CCTING_DIR`), in `glyphs`: status, stdout, stderr.
fn request(command: &str, args: &[&str], root: &Path, folder: Option<&str>, glyphs: Value) -> (i32, String, String) {
    request_with_projects(command, args, root, folder, glyphs, projects())
}

fn request_with_projects(
    command: &str, args: &[&str], root: &Path, folder: Option<&str>, glyphs: Value, projects: Arc<Table>,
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
    let answer = NavCliCommand(|_, _| false).answer(&CliCommandCall { request: &request, index_root: root.to_path_buf(), projects, fresh_sync: None });
    (answer.exit_code, answer.stdout, answer.stderr)
}

/// `command args` answered by the server from the index at `root`, in Unicode glyphs: status, stdout, stderr.
fn serve(command: &str, args: &[&str], root: &Path) -> (i32, String, String) {
    request(command, args, root, None, serde_json::to_value(GlyphChoice::of(&UNICODE_GLYPHS)).unwrap())
}

#[test]
fn zit_the_server_answers_from_the_index_root_and_says_what_stopped_it() {
    let root = Path::new("/fixture");
    let ascii = json!({"unicode": false, "colors": false, "clackUnicode": false});
    for (command, args, root, glyphs, code, out, err) in [
        ("cycles", &[][..], root, None, 0, "✓ No circular imports found\n", ""),
        ("cycles", &[][..], root, Some(ascii), 0, "[OK] No circular imports found\n", ""),
        ("cycles", &["--bogus"][..], root, None, 1, "", "error: unknown option '--bogus'\n"),
        // The object's first member is the listing from a settled read, complete or incomplete.
        ("files", &["--json"][..], root, None, 0, "{\n  \"files\": [\n    {\n", ""),
        ("cycles", &[][..], Path::new("/absent"), None, 1, "", "✗ cycles failed: unregistered project "),
        ("callers", &["x"][..], root, Some(json!("plain")), 1, "", "callers failed: the request's glyphs are not a glyph choice: "),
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
    let root = Path::new("/fixture");
    let projects = projects();
    let handle = projects.open_in(root, None).unwrap();
    // Seeded straight on the cached project, outside the seam, so the error is still pending when `node` runs.
    handle.record_error(graph_data::GraphError::ReadOnly);
    let glyphs = serde_json::to_value(GlyphChoice::of(&UNICODE_GLYPHS)).unwrap();
    let (status, _, stderr) = request_with_projects(
        "node", &["--file", "src/a.ts", "--symbols-only", "--json"], root, None, glyphs.clone(), projects.clone(),
    );
    assert_eq!(status, 0, "{stderr}");
    assert!(handle.take_error().is_none());
    let (status, _, stderr) = request_with_projects(
        "callers", &["src/a.ts#1"], root, None, glyphs, projects,
    );
    assert_eq!(status, 0, "{stderr}");
    assert!(stderr.is_empty(), "{stderr}");
}

/// With the project's only index in `.custom`, a request naming `.custom` (spec rule 39) answers from it, and
/// one naming no folder looks in the default folder, where there is none.
#[test]
fn zit_the_server_opens_the_index_in_the_requests_folder() {
    let root = Path::new("/custom");
    let unicode = serde_json::to_value(GlyphChoice::of(&UNICODE_GLYPHS)).unwrap();
    for (folder, code, out, err) in [
        (Some(".custom"), 0, "✓ No circular imports found\n", ""),
        (None, 1, "", "✗ cycles failed: unregistered project "),
    ] {
        let (status, stdout, stderr) = request("cycles", &[], root, folder, unicode.clone());
        assert_eq!(status, code, "{folder:?}: {stderr}");
        assert!(stdout.starts_with(out) && (out.is_empty() == stdout.is_empty()), "{folder:?}: {stdout}");
        assert!(stderr.starts_with(err) && (err.is_empty() == stderr.is_empty()), "{folder:?}: {stderr}");
    }
}
