// codechi:test zit
use ::repo_state::Vcs;
use ::shared::{Language, NodeKind};
use ::tool_grep::handlers::grep::handle_grep;
use ::tool_support::handlers::test_graph::symbol;
use ::tool_support::project::test_project::{file_record, TestProject};
use ::tool_support::project::IndexedProject;
use serde_json::json;

use crate::partial_folder::{head_file_source, init_git, layered_sparse_over};

#[test]
fn zit_layered_sparse_grep_left_out_uses_commit_not_stray_file() {
    let nodes = [symbol("beta", NodeKind::Function, "beta", "outside/b.rs", 1)];
    let files = [file_record("outside/b.rs", Language::Rust, 1)];
    let base = TestProject::with_rows("layered-grep-left-out", &nodes, &[], &files, true);
    init_git(base.root());
    let (base, top) = layered_sparse_over(base);
    assert!(!top.path.join("outside/b.rs").exists());
    std::fs::create_dir_all(top.path.join("outside")).unwrap();
    std::fs::write(top.path.join("outside/b.rs"), "pub fn stray_only() {}\n").unwrap();
    assert!(matches!(::shared::git::default_vcs().sparse_leaves_out(&top.path, "outside/b.rs"), Ok(true)));
    let project = IndexedProject::open_overlay(&top.path, &[base.root().to_path_buf()]).unwrap();
    for (pattern, count) in [("beta", 1), ("stray_only", 0)] {
        let args = json!({"pattern": pattern, "json": true}).as_object().unwrap().clone();
        let result = handle_grep(&project, &args, None);
        let text = &result.content[0].text;
        assert!(!result.is_error, "{pattern}: {text}");
        let answer: serde_json::Value = serde_json::from_str(text).unwrap();
        assert_eq!(answer["totalHits"], count, "{pattern}: {text}");
        if count == 1 {
            assert_eq!(answer["groups"][0]["path"], "outside/b.rs", "{text}");
            assert_eq!(answer["groups"][0]["hits"][0]["text"], "pub fn beta() {}", "{text}");
        }
    }
}

#[test]
fn zit_layered_sparse_grep_unknown_failed_top_counts_unread() {
    let nodes = [symbol("alpha", NodeKind::Function, "alpha", "inside/a.rs", 1)];
    let files = [file_record("inside/a.rs", Language::Rust, 1)];
    let base = TestProject::with_rows("layered-grep-unknown", &nodes, &[], &files, true);
    let (base, top) = layered_sparse_over(base);
    let project = IndexedProject::open_overlay(&top.path, &[base.root().to_path_buf()]).unwrap();
    std::fs::write(top.path.join("inside/a.rs"), "pub fn alpha() { disk(); }\n").unwrap();
    std::fs::write(top.path.join(".git/config"), "[broken\n").unwrap();
    let args = json!({"pattern":"alpha"}).as_object().unwrap().clone();
    let result = handle_grep(&project, &args, None);
    let text = &result.content[0].text;
    assert!(!result.is_error, "{text}");
    assert!(text.contains("1 indexed file could not be read"), "{text}");
    assert!(!text.contains("disk()"), "{text}");
}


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
    if held {
        std::fs::write(top.path.join("inside/a.rs"), "pub fn alpha() -> u8 { 1 }\n").unwrap();
    }
    assert!(!top.path.join("outside/b.rs").exists());
    let project = IndexedProject::open_overlay(&top.path, &[base.root().to_path_buf()])
        .unwrap()
        .with_file_source(head_file_source(&top.path));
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
