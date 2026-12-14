use graph_reader::contracts::rows::t_node;
use shared_model::{Node, NodeKind};

use explore_fixtures::ALPHA_SOURCE as SOURCE;

pub fn project() -> project_fake::FakeProject {
    let node = Node { file_path: "src/a.ts".into(), end_line: 2, ..t_node("alphaFlow", NodeKind::Function) };
    let tree = explore_fixtures::indexed_source(&node, SOURCE);
    let mut project = project_fake::FakeProject::with_rows(&tree.dir.path, &tree.rows()).unwrap();
    project.sources.insert(tree.path, tree.text, tree.record.modified_at);
    project.on_close(move || drop(tree.dir))
}
