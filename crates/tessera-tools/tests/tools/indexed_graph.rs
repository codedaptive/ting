//! Real database and source setup for the program acceptance tests.
use project_fake::test_graph::graph_files;
use shared_model::{Edge, Node};
use tool_support_project::test_project::TestProject;

pub fn graph_project(label: &str, nodes: &[Node], edges: &[Edge]) -> TestProject {
    let files = graph_files(nodes);
    let project = TestProject::with_rows(label, nodes, edges, &files, true);
    for file in files {
        write_at_one_second(&project.root().join(file.path), "");
    }
    project
}

pub fn source_project(label: &str, sources: &[(&str, &str)], nodes: &[Node], edges: &[Edge]) -> TestProject {
    let files: Vec<_> = sources.iter().map(|(path, text)| project_fake::record(path, shared_model::Language::Rust, text, 1)).collect();
    let project = TestProject::with_rows(label, nodes, edges, &files, true);
    for (path, text) in sources {
        write_at_one_second(&project.root().join(path), text);
    }
    project
}

/// Write `text` to `path` (making its folder) with its mtime at 1,000 ms since the epoch.
pub(crate) fn write_at_one_second(path: &std::path::Path, text: &str) {
    std::fs::create_dir_all(path.parent().expect("a parent")).expect("make the folder");
    std::fs::write(path, text).expect("write the file");
    let file = std::fs::File::options().write(true).open(path).expect("open the file");
    let at = std::time::UNIX_EPOCH + std::time::Duration::from_millis(1_000);
    file.set_modified(at).expect("set the mtime");
}
