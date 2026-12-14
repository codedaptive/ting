//! `<program> orphans --base <ref>` through the built binary and a machine server over a real git
//! repository and index: reports name the one added symbol nothing calls, and an unknown ref fails.

use index_project::build_project_index;
use index_types::IndexOptions;
use shared::test_repo::git;
use shared::test_support::TempDir;
use std::path::Path;
use std::process::Command;
use std::time::Duration;
use store::location::database_path;

/// `orphans <args>` run from `/` with a machine server of its own.
fn run(args: &[&str]) -> (i32, String, String) {
    let state = TempDir::new("cli-orphans-state");
    let server = crate::process::State::new(&state.path);
    let output = server.command(Path::new("/")).env_remove("CCTING_MCP_TOOLS").arg("orphans").args(args).output().unwrap();
    (output.status.code().unwrap(), String::from_utf8(output.stdout).unwrap(), String::from_utf8(output.stderr).unwrap())
}

const UTIL: &str = "export function helper(): number {\n  return 1;\n}\n";
const A: &str = "import { helper } from './util';\n\nexport function useA(): number {\n  return helper();\n}\n";

fn write(root: &Path, rel: &str, text: &str) {
    let path = root.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// Fork __tests__/extensions/queries/orphans-extension.test.ts:53-73 at 4fdda779: C1 (tagged) holds `helper` in
/// src/util.ts, called from src/a.ts; C2 appends the uncalled `lonelyNew` to src/util.ts; then a real index.
fn fixture(label: &str) -> TempDir {
    let tmp = TempDir::new(label);
    let root = tmp.path.as_path();
    git(root, &["init", "-q"]);
    write(root, "src/util.ts", UTIL);
    write(root, "src/a.ts", A);
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "-m", "C1"]);
    git(root, &["tag", "C1"]);
    write(root, "src/util.ts", &format!("{UTIL}\nexport function lonelyNew(): number {{\n  return 5;\n}}\n"));
    git(root, &["commit", "-q", "-am", "C2: add lonelyNew"]);
    let options = IndexOptions { threads: 1, ..IndexOptions::default() };
    let built = build_project_index(root, &database_path(root), &options, Duration::ZERO, &mut |_| {}, None)
        .unwrap();
    assert!(built.success, "{built:?}");
    tmp
}

fn short_c1(root: &Path) -> String {
    let output = Command::new("git").args(["rev-parse", "--short=7", "C1"]).current_dir(root).output().unwrap();
    assert!(output.status.success());
    String::from_utf8(output.stdout).unwrap().trim().to_string()
}

// Fork orphans-extension.test.ts:208-218.
pub(crate) fn rit_base_text_report_lists_lonely_new() {
    let p = fixture("cli-orphans-text");
    let repo = p.path.to_str().unwrap();
    let (code, out, err) = run(&["--base", "C1", "-p", repo]);
    assert_eq!((code, err.as_str()), (0, ""), "{out}");
    let lines: Vec<&str> = out.split('\n').collect();
    assert_eq!(lines[0], format!("orphans — C1...HEAD (merge base {})", short_c1(&p.path)));
    for prefix in ["excluded:", "added symbols:"] {
        assert!(lines.iter().any(|line| line.starts_with(prefix)), "{prefix}: {out}");
    }
    // lonelyNew is the one certain orphan: its entry line is the first entry of the first list (the line after a
    // heading that counts one), not the guessed list. The headings' wording is not compared.
    let entry = lines
        .iter()
        .position(|line| line.starts_with("  src/util.ts:") && line.ends_with("  function  lonelyNew"))
        .unwrap_or_else(|| panic!("{out}"));
    assert_eq!(entry, 3, "{out}");
    assert!(lines[2].ends_with(" (1)"), "{out}");
}

// Fork orphans-extension.test.ts:220-226.
pub(crate) fn rit_base_json_report_parses_and_names_lonely_new() {
    let p = fixture("cli-orphans-json");
    let repo = p.path.to_str().unwrap();
    let (code, out, err) = run(&["--base", "C1", "--json", "-p", repo]);
    assert_eq!((code, err.as_str()), (0, ""), "{out}");
    let report: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(report["basis"], "C1...HEAD");
    let names: Vec<&str> = report["orphans"].as_array().unwrap().iter().filter_map(|o| o["name"].as_str()).collect();
    assert!(names.contains(&"lonelyNew"), "{out}");
}

// Fork orphans-extension.test.ts:235-240.
pub(crate) fn rit_unknown_base_is_stderr_and_failure() {
    let p = fixture("cli-orphans-bad-base");
    let repo = p.path.to_str().unwrap();
    let (code, out, err) = run(&["--base", "nope", "-p", repo]);
    assert_eq!((code, out.as_str()), (1, ""));
    assert!(err.contains("nope"), "{err}");
}
