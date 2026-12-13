use shared::{Language, Node, NodeKind};
use std::fs;
use tool_explore_gather::gather_explore;
use tool_support_project::test_project::{file_record, TestProject};

const SOURCE: &str = "export function alpha() {}\n";

fn alpha() -> Node {
    Node {
        name: "alpha".into(),
        qualified_name: "alpha".into(),
        end_line: 1,
        ..tool_support_project::test_project::node(
            "src/a.ts#alpha",
            NodeKind::Function,
            "src/a.ts",
            Language::Typescript,
        )
    }
}

/// A project with `src/a.ts` on disk and indexed, with its one function `alpha`.
fn project_with_a_file(label: &str) -> TestProject {
    let files = [file_record("src/a.ts", Language::Typescript, 1)];
    let project = TestProject::with_rows(label, &[alpha()], &[], &files, true);
    fs::create_dir_all(project.root().join("src")).expect("make the src folder");
    fs::write(project.root().join("src/a.ts"), SOURCE).expect("write a.ts");
    project
}

#[test]
fn a_path_on_disk_is_pinned_when_there_is_no_focus() {
    let store = project_with_a_file("gather-pin");
    let g = gather_explore(&store.open(), "explain src/a.ts alpha", 5, None).expect("gather");
    assert_eq!(g.pinned, ["src/a.ts"]);
    assert!(!g.focus_dropped);
}

#[test]
fn a_pinned_path_outside_the_focus_is_dropped_and_flagged() {
    let store = project_with_a_file("gather-focus");
    let prefixes = vec!["src/other".to_string()];
    let g = gather_explore(&store.open(), "explain src/a.ts alpha", 5, Some(prefixes.as_slice())).expect("gather");
    assert!(g.pinned.is_empty());
    assert!(g.focus_dropped);
}

#[test]
fn a_path_missing_from_disk_is_never_pinned() {
    let store = project_with_a_file("gather-missing");
    let g = gather_explore(&store.open(), "explain src/missing.ts alpha", 5, None).expect("gather");
    assert!(!g.pinned.iter().any(|p| p == "src/missing.ts"));
}

#[test]
fn a_named_symbol_seeds_the_subgraph() {
    let store = project_with_a_file("gather-named");
    let g = gather_explore(&store.open(), "alpha", 5, None).expect("gather");
    assert!(g.subgraph.nodes().iter().any(|n| n.name == "alpha"));
}
