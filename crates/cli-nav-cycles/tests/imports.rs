//! Import cycle rendering and exit status for a directed file graph.

use project_fake::FakeProject;
use shared_model::EdgeKind;

fn indexed(imports: &[(&str, &str)]) -> FakeProject {
    let paths: std::collections::BTreeSet<_> = imports.iter().flat_map(|&(a, b)| [a, b]).collect();
    let nodes: Vec<_> = paths.iter().map(|p| project_fake::node(p, p, "file", "typescript", p, 1)).collect();
    let edges: Vec<_> = imports.iter().map(|(from, to)| {
        let mut edge = project_fake::edge(from, to, serde_json::Value::Null, 1);
        edge.kind = EdgeKind::Imports;
        edge
    }).collect();
    let rows = graph_data::StoreBatch { nodes: &nodes, edges: &edges, ..Default::default() };
    FakeProject::with_rows("/repo", &rows).unwrap()
}

fn ring(count: usize) -> FakeProject {
    let paths: Vec<_> = (0..count).map(|i| format!("src/f{i:02}.ts")).collect();
    let edges: Vec<_> = (0..count).map(|i| (paths[i].as_str(), paths[(i+1)%count].as_str())).collect();
    indexed(&edges)
}

fn run_in(project: &FakeProject, flags: &[&str]) -> (i32, String) {
    let mut args = cli_nav_support::NavArgs::default();
    for flag in flags { args.options.insert(flag.to_string(), "true".into()); }
    let mut out = Vec::new();
    let code = cli_nav_cycles::answer_cycles(project, &args, &cli_support_terminal::UNICODE_GLYPHS, &mut out).unwrap();
    (code, String::from_utf8(out).unwrap())
}

fn masked(out: &str) -> serde_json::Value {
    let mut value: serde_json::Value = serde_json::from_str(out).unwrap();
    let layers = value["indexState"].as_array().unwrap();
    assert_eq!(layers.len(), 1);
    assert!(layers[0]["folder"].is_string() && layers[0]["revision"].is_null());
    assert_eq!(layers[0]["writes"], 1);
    value["indexState"] = "[state]".into();
    value
}

const A_TO_B: (&str, &str) = ("src/a.ts", "src/b.ts");
const B_TO_A: (&str, &str) = ("src/b.ts", "src/a.ts");

#[test]
fn rit_a_circular_import_lists_its_files_and_exits_one() {
    // fork 4fdda779 __tests__/cli-cycles.test.ts:55
    let dir = indexed(&[A_TO_B, B_TO_A, ("src/plain.ts", "src/a.ts")]);
    let (status, out) = run_in(&dir, &[]);
    assert_eq!(status, 1);
    assert!(out.contains("Circular imports: 1 group, 2 files"), "{out}");
    assert!(out.contains("src/a.ts") && out.contains("src/b.ts"), "{out}");
    assert!(!out.contains("src/plain.ts"), "{out}");
}

#[test]
fn rit_json_prints_the_whole_report_and_still_exits_one() {
    // fork 4fdda779 __tests__/cli-cycles.test.ts:70
    let dir = indexed(&[A_TO_B, B_TO_A]);
    let (status, out) = run_in(&dir, &["--json"]);
    assert_eq!(status, 1);
    assert_eq!(masked(&out), serde_json::json!({"count": 1, "cycles": [["src/a.ts", "src/b.ts"]], "indexState": "[state]"}));
}

#[test]
fn rit_a_project_without_cycles_says_so_and_exits_zero() {
    // fork 4fdda779 __tests__/cli-cycles.test.ts:81
    let dir = indexed(&[B_TO_A]);
    let (status, out) = run_in(&dir, &[]);
    assert_eq!(status, 0);
    assert!(out.contains("No circular imports found"), "{out}");
    let (status, out) = run_in(&dir, &["--json"]);
    assert_eq!(status, 0);
    assert_eq!(masked(&out), serde_json::json!({"count": 0, "cycles": [], "indexState": "[state]"}));
}

#[test]
fn rit_a_long_group_shows_its_first_files_and_json_all_of_them() {
    // fork 4fdda779 __tests__/cli-cycles.test.ts:96
    let dir = ring(14);
    let (status, out) = run_in(&dir, &[]);
    assert_eq!(status, 1);
    assert!(out.contains("1. 14 files"), "{out}");
    assert!(out.contains("src/f11.ts"), "{out}");
    assert!(!out.contains("src/f12.ts"), "{out}");
    assert!(out.contains("... and 2 more (--json lists them all)"), "{out}");
    let parsed: serde_json::Value = serde_json::from_str(&run_in(&dir, &["--json"]).1).unwrap();
    let cycles = parsed["cycles"].as_array().unwrap();
    assert_eq!(cycles.len(), 1);
    assert_eq!(cycles[0].as_array().unwrap().len(), 14);
}
