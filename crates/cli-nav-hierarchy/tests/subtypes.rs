//! Rust test modules and TypeScript subclass chains over the project interface.

use project_fake::FakeProject;
use serde_json::Value;
use shared_model::EdgeKind;

fn fixture() -> FakeProject {
    let rs = "store-real/src/lib.rs";
    let ts = "ts/shapes.ts";
    let mut store = project_fake::node("Store", "Store", "trait", "rust", "api/src/lib.rs", 1);
    // The trait is declared at the crate root with no enclosing module.
    store.qualified_name = store.name.clone();
    let nodes = [
        store,
        project_fake::node("RealStore", "RealStore", "struct", "rust", rs, 2),
        project_fake::node("MockStore", "MockStore", "struct", "rust", rs, 8),
        project_fake::node("save", "save", "function", "rust", "app/src/lib.rs", 2),
        project_fake::node("Shape", "Shape", "interface", "typescript", ts, 1),
        project_fake::node("Square", "Square", "class", "typescript", ts, 2),
        project_fake::node("Cube", "Cube", "class", "typescript", ts, 3),
        project_fake::node("MockShape", "MockShape", "class", "typescript", "ts/__tests__/mock-shape.ts", 2),
    ];
    let relation = |a, b, kind| {
        let mut edge = project_fake::edge(a, b, Value::Null, 1);
        edge.kind = kind;
        edge
    };
    let edges = [
        relation("RealStore", "Store", EdgeKind::Implements),
        relation("MockStore", "Store", EdgeKind::Implements),
        relation("save", "Store", EdgeKind::Calls),
        relation("Square", "Shape", EdgeKind::Implements),
        relation("MockShape", "Shape", EdgeKind::Implements),
        relation("Cube", "Square", EdgeKind::Extends),
    ];
    let rows = graph_data::StoreBatch { nodes: &nodes, edges: &edges, ..Default::default() };
    let mut project = FakeProject::with_rows("/repo", &rows).unwrap();
    project.put(rs, "\npub struct RealStore;\n\n\n#[cfg(test)]\nmod tests {\n\nstruct MockStore;\n}\n");
    project
}

fn run_fixture(args: &[&str]) -> (i32, String, String) {
    let project = fixture();
    let (flags, limit, _) = cli_nav_options::nav_command_form("implementations").unwrap();
    let words = args.iter().map(|arg| arg.to_string()).collect::<Vec<_>>();
    let options = cli_nav_support::parse_nav_args("implementations", &words, flags, limit).unwrap();
    let mut out = Vec::new();
    let code = cli_nav_hierarchy::answer_implementations(
        &project, &project.root, &options, &cli_support_terminal::UNICODE_GLYPHS, &mut out,
    ).unwrap();
    (code, String::from_utf8(out).unwrap(), String::new())
}

/// The fork's `json` (lines 34-38): `--json`, status 0, stdout parsed.
fn json(args: &[&str]) -> Value {
    let mut full = args.to_vec();
    full.push("--json");
    let (code, out, err) = run_fixture(&full);
    assert_eq!(code, 0, "{err}");
    serde_json::from_str(&out).unwrap_or_else(|e| panic!("{e}: {out}"))
}

/// The line whose whitespace-separated words are `words`: the fork's `\s+` regexes, one line each.
fn line_of<'a>(out: &'a str, words: &[&str]) -> Option<&'a str> {
    out.lines().find(|line| line.split_whitespace().eq(words.iter().copied()))
}

fn rows_of(definition: &Value) -> &Vec<Value> {
    definition["implementations"].as_array().unwrap()
}

#[path = "cases/implementors.rs"]
mod implementors;
