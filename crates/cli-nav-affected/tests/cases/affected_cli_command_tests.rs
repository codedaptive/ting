//! The affected command's answer in the server, over a real index opened through a server table.

use cli_nav_affected::AffectedCliCommand;
use ::cli_support::{GlyphChoice, ASCII_GLYPHS};
use ::server_core::projects::OpenProjects;
use ::server_core::protocol::{CliCommand, CliCommandCall, CliCommandRequest};
use ::tool_support::project::open_indexed_project;
use std::sync::Arc;
use ::index::{index_repo, IndexOptions};
use ::search::search::corpus::SearchWriter;
use ::shared::test_support::TempDir;
use ::store::{location::database_path, Store};
use std::path::Path;

/// The server's answer to `affected <args>` for the index at `root`, with `input` as the request's stdin: exit
/// code, stdout, stderr.
fn run(args: &[&str], root: &Path, input: &str) -> (i32, String, String) {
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
    let projects = Arc::new(OpenProjects::new(Arc::new(open_indexed_project), None));
    let answer = AffectedCliCommand.answer(&CliCommandCall { request: &request, index_root: root.to_path_buf(), projects, fresh_sync: None });
    (answer.exit_code, answer.stdout, answer.stderr)
}

fn indexed(label: &str, files: &[(&str, &str)]) -> TempDir {
    let dir = TempDir::new(label);
    for (name, body) in files {
        let path = dir.path.join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, body).unwrap();
    }
    let db = database_path(&dir.path);
    let store = Store::open_writer(&db).unwrap();
    let mut sidecar = SearchWriter::open(&db).unwrap();
    let options = IndexOptions { threads: 1, ..IndexOptions::default() };
    assert!(index_repo(&dir.path, &store, &options, &mut sidecar, &mut |_| {}, None).unwrap().success);
    store.close().unwrap();
    dir
}

fn quiet(dir: &Path, args: &[&str]) -> Vec<String> {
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

fn conventions() -> TempDir {
    indexed("affected-conventions", &[
        ("go.mod", "module example.com/demo\n\ngo 1.22\n"),
        ("math.go", "package demo\n\nfunc Add(a, b int) int { return a + b }\n"),
        ("math_test.go", "package demo\n\nimport \"testing\"\n\nfunc TestAdd(t *testing.T) { if Add(1, 2) != 3 { t.Fatal(\"boom\") } }\n"),
        ("pkg/calc.py", "def add(a, b):\n    return a + b\n"),
        ("pkg/test_calc.py", "from pkg.calc import add\n\ndef test_add():\n    assert add(1, 2) == 3\n"),
        ("src/main/kotlin/app/Calc.kt", "package app\n\nclass Calc {\n    fun add(a: Int, b: Int): Int = a + b\n}\n"),
        ("src/test/kotlin/app/CalcTest.kt", "package app\n\nclass CalcTest {\n    fun addsNumbers() { Calc().add(1, 2) }\n}\n"),
        ("src/wire_format.h", "#pragma once\n\nint ByteSize(int value);\n"),
        ("src/wire_format.cc", "#include \"wire_format.h\"\n\nint ByteSize(int value) { return value; }\n"),
        ("src/wire_format_unittest.cc", "#include \"wire_format.h\"\n\nvoid ComputesByteSize() { ByteSize(1); }\n"),
        ("include/llvm/ADT/FoldingSet.h", "#pragma once\n\nint FoldingSetSize();\n"),
        ("lib/Support/FoldingSet.cpp", "#include \"llvm/ADT/FoldingSet.h\"\n\nint FoldingSetSize() { return 0; }\n"),
        ("unittests/ADT/FoldingSet.cpp", "#include \"llvm/ADT/FoldingSet.h\"\n\nvoid SizesTheSet() { FoldingSetSize(); }\n"),
    ])
}

fn globs() -> TempDir {
    let py = "from math_utils import add_one\n\ndef test_add_one():\n    assert add_one(1) == 2\n";
    indexed("affected-globs", &[
        ("math_utils.py", "def add_one(value):\n    return value + 1\n"),
        ("tests/test_math_utils.py", py), ("tests/unit/test_math_utils.py", py),
        ("tests/unit/deep/test_math_utils.py", py), ("other/tests/test_math_utils.py", py),
        ("checks/math_check.py", py), ("tests/test_math_utils.py.bak", "# a backup, not a test\n"),
        ("tests/.hidden.py", "# a dotfile the filter names\n"),
        ("src/login.ts", "export function login(user: string): boolean { return user.length > 0; }\n"),
        ("e2e/login.spec.ts", "import { login } from '../src/login';\ntest('logs in', () => login('a'));\n"),
        ("apps/web/e2e/login.spec.ts", "import { login } from '../../../src/login';\ntest('logs in', () => login('a'));\n"),
        ("xe2e/login.spec.ts", "import { login } from '../src/login';\ntest('logs in', () => login('a'));\n"),
    ])
}

/// The fork's `cli-affected-paths` fixture: src/util.ts ← src/helper.ts ← src/helper.test.ts.
fn fork_paths(label: &str) -> TempDir {
    indexed(label, &[
        ("src/util.ts", "export function util(x: number){ return x + 1; }\n"),
        ("src/helper.ts", "import { util } from './util';\nexport function helper(){ return util(1); }\n"),
        ("src/helper.test.ts", "import { helper } from './helper';\ntest('t', () => helper());\n"),
    ])
}

#[path = "affected_paths.rs"]
mod affected_paths;
#[path = "affected_stdin.rs"]
mod affected_stdin;
