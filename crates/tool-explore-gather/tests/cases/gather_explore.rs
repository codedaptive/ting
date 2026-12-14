use graph_reader::contracts::rows::node;
use shared_model::{Language, Node, NodeKind};
use tool_explore_gather::gather_explore;

fn project_with_a_file() -> project_fake::FakeProject {
    let alpha = Node {
        end_line: 1,
        ..node("src/a.ts#alpha", NodeKind::Function, "alpha", "alpha", "src/a.ts", Language::Typescript, 1)
    };
    let tree = explore_fixtures::indexed_source(&alpha, "export function alpha() {}\n");
    let mut project = project_fake::FakeProject::with_rows(&tree.dir.path, &tree.rows()).unwrap();
    project.sources.insert(tree.path, tree.text, tree.record.modified_at);
    project.on_close(move || drop(tree.dir))
}

#[test]
fn a_path_on_disk_is_pinned_when_there_is_no_focus() {
    let store = project_with_a_file();
    let g = gather_explore(&store, "explain src/a.ts alpha", 5, None).expect("gather");
    assert_eq!(g.pinned, ["src/a.ts"]);
    assert!(!g.focus_dropped);
}

#[test]
fn a_pinned_path_outside_the_focus_is_dropped_and_flagged() {
    let store = project_with_a_file();
    let prefixes = vec!["src/other".to_string()];
    let g = gather_explore(&store, "explain src/a.ts alpha", 5, Some(prefixes.as_slice())).expect("gather");
    assert!(g.pinned.is_empty());
    assert!(g.focus_dropped);
}

#[test]
fn a_path_missing_from_disk_is_never_pinned() {
    let store = project_with_a_file();
    let g = gather_explore(&store, "explain src/missing.ts alpha", 5, None).expect("gather");
    assert!(!g.pinned.iter().any(|p| p == "src/missing.ts"));
}

#[test]
fn a_named_symbol_seeds_the_subgraph() {
    let store = project_with_a_file();
    let g = gather_explore(&store, "alpha", 5, None).expect("gather");
    assert!(g.subgraph.nodes().iter().any(|n| n.name == "alpha"));
}

fn assert_directory_miss(project: &project_fake::FakeProject, path: &str) {
    let query = format!("alpha {path}");
    let answer = gather_explore(project, &query, 5, None).unwrap();
    assert_eq!(answer.match_query, query);
    assert!(answer.pinned.is_empty() && answer.unresolved_paths.is_empty() && answer.outside_paths.is_empty());
    assert!(answer.subgraph.nodes().iter().any(|node| node.name == "alpha"));
}

#[test]
fn directory_inside_root_is_a_miss() {
    let mut project = project_with_a_file();
    project.sources.insert(project.root.join("src/nested/file"), b"", 1);
    assert_directory_miss(&project, "src/nested");
}

#[test]
fn directory_outside_root_is_a_miss() {
    let mut project = project_with_a_file();
    for path in ["../other/src", "/usr/lib"] {
        project.sources.insert(project.root.join(path).join("file"), b"", 1);
        assert_directory_miss(&project, path);
    }
    project.sources.symlink(project.root.join("src/external"), "/usr/lib");
    assert_directory_miss(&project, "src/external");
}

#[test]
fn symlink_loops_are_not_reported_as_missing_files() {
    let mut project = project_with_a_file();
    let path = project.root.join("src/loop");
    project.sources.symlink(&path, &path);
    let error = gather_explore(&project, "explain src/loop", 4, None).err().unwrap();
    assert_eq!(error, "checking source `src/loop`: symbolic link loop");
}

#[test]
fn nul_is_a_path_error() {
    let message = gather_explore(&project_with_a_file(), "src/bad\0path", 4, None).err().unwrap();
    assert!(message.starts_with("checking source `src/bad\0path`: "), "{message}");
}
