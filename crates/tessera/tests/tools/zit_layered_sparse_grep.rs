// codechi:test zit
use ::shared::{Language, NodeKind};
use ::tool_grep::handlers::grep::handle_grep;
use ::tool_support::handlers::test_graph::symbol;
use ::tool_support::project::test_project::{file_record, TestProject};
use ::tool_support::project::IndexedProject;
use serde_json::json;

use crate::partial_folder::{init_git, layered_sparse_over};

fn layered_sparse_grep(held: bool) {
    let nodes = [
        symbol("alpha", NodeKind::Function, "alpha", "inside/a.rs", 1),
        symbol("beta", NodeKind::Function, "beta", "outside/b.rs", 1),
    ];
    let files = [
        file_record("inside/a.rs", Language::Rust, 1),
        file_record("outside/b.rs", Language::Rust, 1),
    ];
    let base = TestProject::with_rows("layered-sparse-grep", &nodes, &[], &files, true);
    init_git(base.root());
    let (base, top) = layered_sparse_over(base);
    if !held {
        std::fs::create_dir_all(top.path.join("outside")).unwrap();
        std::fs::write(top.path.join("outside/b.rs"), "pub fn beta() {}\n").unwrap();
    } else {
        std::fs::write(top.path.join("inside/a.rs"), "pub fn alpha() -> u8 { 1 }\n").unwrap();
    }
    let project = IndexedProject::open_overlay(&top.path, &[base.root().to_path_buf()]).unwrap();
    let args = json!({"pattern": if held { "alpha" } else { "beta" }})
        .as_object()
        .unwrap()
        .clone();
    let result = handle_grep(&project, &args, None);
    let text = &result.content[0].text;
    assert!(!result.is_error, "{text}");
    if held {
        assert!(text.contains("inside/a.rs (changed since indexed"), "{text}");
    } else {
        assert!(text.contains("outside/b.rs"), "{text}");
        let lines: Vec<&str> = text.lines().collect();
        let file = lines.iter().position(|line| line.contains("outside/b.rs")).unwrap();
        let hit = lines.get(file + 1).copied().unwrap_or("");
        assert!(hit.trim_start().starts_with("L1:") && hit.contains("beta"), "{text}");
        assert!(!text.contains("changed since indexed"), "{text}");
    }
}

#[test]
fn zit_layered_sparse_grep_outside_hit_unmarked() {
    layered_sparse_grep(false);
}

#[test]
fn zit_layered_sparse_grep_held_changed_marked() {
    layered_sparse_grep(true);
}
