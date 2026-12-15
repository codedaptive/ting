//! Affected path selection over an in-memory project with explicit file dependencies.

use cli_nav_affected::AffectedCliCommand;
use cli_support_terminal::{GlyphChoice, ASCII_GLYPHS};
use project_fake::{FakeProject, Table};
use tool_protocol::{CliCommand, CliCommandCall, CliCommandRequest};
use std::sync::Arc;

/// The server's answer to `affected <args>` for the index at `root`, with `input` as the request's stdin: exit
/// code, stdout, stderr.
fn run(args: &[&str], project: &Arc<FakeProject>, input: &str) -> (i32, String, String) {
    let root = &project.root;
    let request = CliCommandRequest {
        command: "affected".into(),
        args: args.iter().map(|arg| arg.to_string()).collect(),
        launch_dir: root.to_path_buf(),
        start: root.to_path_buf(),
        start_is_root: false,
        folder: None,
        glyphs: serde_json::json!(GlyphChoice::of(&ASCII_GLYPHS)),
        env: Default::default(),
        stdin: Some(input.to_string()),
    };
    let mut table = Table::default();
    table.register(None, project.clone());
    let projects = Arc::new(table);
    let answer = AffectedCliCommand(|_, _| false).answer(&CliCommandCall { request: &request, index_root: root.to_path_buf(), projects, fresh_sync: None });
    (answer.exit_code, answer.stdout, answer.stderr)
}

fn indexed(label: &str, calls: &[(&str, &str)], isolated: &[&str]) -> Arc<FakeProject> {
    let paths: std::collections::BTreeSet<_> = calls.iter().flat_map(|&(a, b)| [a, b]).chain(isolated.iter().copied()).collect();
    let nodes: Vec<_> = paths.iter().map(|path| {
        project_fake::node(path, path, "function", "typescript", path, 1)
    }).collect();
    let files: Vec<_> = paths.iter().map(|path| {
        project_fake::record(path, shared_model::Language::Typescript, "", 1)
    }).collect();
    let edges: Vec<_> = calls.iter().map(|(a, b)| project_fake::edge(a, b, serde_json::Value::Null, 1)).collect();
    let rows = graph_data::StoreBatch { nodes: &nodes, files: &files, edges: &edges, references: &[] };
    let mut project = FakeProject::with_rows(format!("/{label}"), &rows).unwrap();
    for path in paths { project.put(path, ""); }
    Arc::new(project)
}

fn quiet(dir: &Arc<FakeProject>, args: &[&str]) -> Vec<String> {
    let mut options = args.to_vec();
    options.push("--quiet");
    let (status, out, err) = run(&options, dir, "");
    assert_eq!(status, 0, "{err}");
    // Under --quiet the completeness line and the `Index:` line end stderr (rule 45, rule 53).
    let ends = err.lines().rev().take(2).collect::<Vec<_>>();
    let complete = |line: &str| line == "Complete." || line.starts_with("May be missing edges: ");
    assert!(
        matches!(ends.as_slice(), [index, line] if index.starts_with("Index: ") && complete(line)),
        "{err}"
    );
    out.lines().map(str::to_string).collect()
}

fn conventions() -> Arc<FakeProject> {
    indexed("affected-conventions", &[
        ("math_test.go", "math.go"),
        ("pkg/test_calc.py", "pkg/calc.py"),
        ("src/test/kotlin/app/CalcTest.kt", "src/main/kotlin/app/Calc.kt"),
        ("src/wire_format_unittest.cc", "src/wire_format.h"),
        ("src/wire_format_unittest.cc", "src/wire_format.cc"),
        ("unittests/ADT/FoldingSet.cpp", "include/llvm/ADT/FoldingSet.h"),
        ("unittests/ADT/FoldingSet.cpp", "lib/Support/FoldingSet.cpp"),
    ], &[])
}

fn globs() -> Arc<FakeProject> {
    indexed("affected-globs", &[
        ("tests/test_math_utils.py", "math_utils.py"),
        ("tests/unit/test_math_utils.py", "math_utils.py"),
        ("tests/unit/deep/test_math_utils.py", "math_utils.py"),
        ("other/tests/test_math_utils.py", "math_utils.py"),
        ("checks/math_check.py", "math_utils.py"),
        ("e2e/login.spec.ts", "src/login.ts"),
        ("apps/web/e2e/login.spec.ts", "src/login.ts"),
        ("xe2e/login.spec.ts", "src/login.ts"),
    ], &["tests/.hidden.py", "tests/test_math_utils.py.bak"])
}

fn fork_paths(label: &str) -> Arc<FakeProject> {
    indexed(label, &[("src/helper.ts", "src/util.ts"), ("src/helper.test.ts", "src/helper.ts")], &[])
}

#[path = "affected_paths.rs"]
mod affected_paths;
#[path = "affected_stdin.rs"]
mod affected_stdin;
