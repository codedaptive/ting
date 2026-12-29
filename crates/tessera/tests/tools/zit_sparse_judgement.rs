use ::repo_state::Vcs;
use ::shared::{Language, NodeKind};
use ::tool_orphans::handlers::inline_check::answer_inline_check;
use ::tool_orphans::handlers::orphaned_by::answer_orphaned_by;
use ::tool_orphans::handlers::reachable::answer_reachable;
use ::tool_orphans::handlers::references::answer_references;
use ::tool_support::folder::is_partial_folder;
use ::tool_support::handlers::test_graph::symbol;
use ::tool_support::project::test_project::{file_record, TestProject};
use ::tool_support::project::IndexedProject;
use serde_json::{json, Value};

use crate::partial_folder::{git, init_git, layered_sparse_over};

#[test]
fn zit_disabled_checkout_references_reads_disk() {
    let nodes = [symbol("beta", NodeKind::Function, "beta", "outside/b.rs", 1)];
    let files = [file_record("outside/b.rs", Language::Rust, 1)];
    let fixture = TestProject::with_rows("disabled-references", &nodes, &[], &files, true);
    init_git(fixture.root());
    git(fixture.root(), &["sparse-checkout", "set", "inside"]);
    git(fixture.root(), &["sparse-checkout", "disable"]);
    assert!(fixture.root().join(".git/info/sparse-checkout").exists());
    assert!(fixture.root().join("outside/b.rs").exists());
    let args = json!({"symbol":"beta"}).as_object().unwrap().clone();
    let result = answer_references(&fixture.open(), &args, None);
    assert!(!result.is_error, "{:?}", result.content);
    let answer: Value = serde_json::from_str(&result.content[0].text).unwrap();
    assert_eq!(answer["files"][0]["file"], "outside/b.rs", "{answer}");
    assert!(answer["files"][0]["hash"].is_string(), "{answer}");
}

#[test]
fn zit_layered_inline_check_left_out_path_reads_the_view() {
    let nodes = [symbol("beta", NodeKind::Function, "beta", "outside/b.rs", 1)];
    let files = [file_record("outside/b.rs", Language::Rust, 1)];
    let base = TestProject::with_rows("layered-inline-left-out", &nodes, &[], &files, true);
    let (base, top) = layered_sparse_over(base);
    git(&top.path, &["sparse-checkout", "disable"]);
    std::fs::write(top.path.join("outside/b.rs"), "pub fn beta() -> u8 { 42 }\n").unwrap();
    git(&top.path, &["add", "outside/b.rs"]);
    git(&top.path, &["-c", "user.name=Test", "-c", "user.email=test@example.invalid", "commit", "-qm", "inline fixture"]);
    git(&top.path, &["sparse-checkout", "set", "inside"]);
    assert!(!top.path.join("outside/b.rs").exists());
    std::fs::create_dir_all(top.path.join("outside")).unwrap();
    std::fs::write(top.path.join("outside/b.rs"), "\nfn disk_only() {}\n").unwrap();
    assert!(matches!(::shared::git::default_vcs().sparse_leaves_out(&top.path, "outside/b.rs"), Ok(true)));
    let project = IndexedProject::open_overlay(&top.path, &[base.root().to_path_buf()]).unwrap();
    let args = json!({"symbol":"beta"}).as_object().unwrap().clone();
    let result = answer_inline_check(&project, &args, None);
    assert!(!result.is_error, "{:?}", result.content);
    let answer: Value = serde_json::from_str(&result.content[0].text).unwrap();
    assert_eq!(answer["id"], "outside/b.rs::beta", "{answer}");
    assert_eq!(answer["inlinable"], true, "{answer}");
    assert_eq!(answer["body"], "42", "{answer}");
}

fn left_out_id(handler: &str) {
    let id = "outside/b.rs::beta";
    let nodes = [symbol(id, NodeKind::Function, "beta", "outside/b.rs", 1)];
    let files = [file_record("outside/b.rs", Language::Rust, 1)];
    let fixture = TestProject::with_rows("left-out-id", &nodes, &[], &files, true);
    init_git(fixture.root());
    git(fixture.root(), &["sparse-checkout", "set", "inside"]);
    assert!(!fixture.root().join("outside/b.rs").exists());
    assert!(matches!(::shared::git::default_vcs().sparse_leaves_out(fixture.root(), "outside/b.rs"), Ok(true)));
    let project = fixture.open();
    let args = match handler {
        "orphaned_by" => json!({"symbols": [id]}),
        _ => json!({"symbol": id}),
    };
    let args = args.as_object().unwrap();
    let result = match handler {
        "references" => answer_references(&project, args, None),
        "reachable" => answer_reachable(&project, args, None),
        "orphaned_by" => answer_orphaned_by(&project, args, None),
        "inline_check" => answer_inline_check(&project, args, None),
        _ => unreachable!(),
    };
    assert!(!result.is_error, "{handler}: {:?}", result.content);
    let answer: Value = serde_json::from_str(&result.content[0].text).unwrap();
    assert_eq!(answer.get("id"), Some(&json!("outside/b.rs::beta")), "{handler}: {answer}");
    assert_eq!(answer.get("file"), Some(&json!("outside/b.rs")), "{handler}: {answer}");
    assert_eq!(answer.get("hash"), Some(&Value::Null), "{handler}: {answer}");
    assert_eq!(answer.get("not_indexed"), Some(&json!("Ting does not index this file: it is ignored, excluded, or not in a language Ting parses.")), "{handler}: {answer}");
    assert!(answer.get("files").is_none(), "{handler}: {answer}");
    assert!(answer.get("not_found").is_none(), "{handler}: {answer}");
}

macro_rules! left_out_id_cases {
    ($($name:ident: $handler:literal),+ $(,)?) => {
        $(#[test] fn $name() { left_out_id($handler); })+
    };
}

left_out_id_cases!(
    zit_left_out_id_references: "references",
    zit_left_out_id_reachable: "reachable",
    zit_left_out_id_orphaned_by: "orphaned_by",
    zit_left_out_id_inline_check: "inline_check",
);

fn partial_folder_sparse_judgement(corrupt: bool, expected: bool) {
    let fixture = TestProject::with_rows("partial-sparse-judgement", &[], &[], &[], true);
    init_git(fixture.root());
    git(fixture.root(), &["sparse-checkout", "set", "inside"]);
    if corrupt {
        std::fs::write(fixture.root().join(".git/index"), b"garbage").unwrap();
    } else {
        git(fixture.root(), &["sparse-checkout", "disable"]);
    }
    assert_eq!(is_partial_folder(fixture.root()), expected);
}

#[test]
fn zit_partial_folder_corrupt_index_is_partial() {
    partial_folder_sparse_judgement(true, true);
}

#[test]
fn zit_partial_folder_disabled_checkout_is_not_partial() {
    partial_folder_sparse_judgement(false, false);
}
