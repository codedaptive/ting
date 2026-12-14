use project_fake::{open_fake_project, Table};
use std::path::Path;
use tool_protocol::contracts;

#[test]
fn opens() {
    for root in [Path::new("/repo"), Path::new("/another/root")] {
        contracts::projects(&Table, root);
    }
}

#[test]
fn fake_handle() {
    for root in [Path::new(""), Path::new("/missing/path")] {
        let handle = open_fake_project()(root).unwrap();
        contracts::project_handle(handle.as_ref(), root);
    }
}

#[test]
fn indexed_project() {
    let mut p = project_fake::FakeProject::default();
    let node: shared_model::Node = serde_json::from_value(serde_json::json!({
        "id":"x","kind":"function","language":"python","name":"x","qualifiedName":"x",
        "filePath":"p/x.py","startLine":1,"endLine":4,"startColumn":0,"endColumn":0,"updatedAt":0
    })).unwrap();
    use graph_api::{FileWrites, NodeReads, StoreBatch};
    p.index.write_batch(&StoreBatch { nodes: &[node], ..Default::default() }).unwrap();
    p.context.add_node(p.index.node_by_id("x").unwrap().unwrap());
    contracts::indexed_project(&p, "p/x.py");
}
