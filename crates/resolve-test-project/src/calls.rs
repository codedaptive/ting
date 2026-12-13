//! Each file calls a local helper and a missing function on every line.

use resolve_base_model::test_support::node;
use crate::TempProject;
use shared_model::{EdgeKind, FileRecord, Language, NodeKind, UnresolvedReference};
use graph_data::StoreBatch;

/// Seed two source files, each with one local and one missing call per line.
pub fn call_project<G, R>(
    size: u32,
    open: impl FnOnce(&std::path::Path) -> G,
    mut write: impl FnMut(&G, &StoreBatch<'_>) -> Result<R, graph_data::GraphError>,
) -> TempProject<G> {
    let t = TempProject::new("resolve-batches", open);
    for path in ["a.ts", "b.ts"] {
        let text = "function helper() {}\nfunction run() {\n".to_owned()
            + &"helper(); missing();\n".repeat(size as usize) + "}\n";
        t.write(path, &text);
        let caller = format!("caller-{path}");
        let target = format!("helper-{path}");
        let mut run = node(&caller, NodeKind::Function, "run", "run", path, Language::Typescript, 2);
        run.end_line = size + 3;
        let nodes = [
            run,
            node(&target, NodeKind::Function, "helper", "helper", path, Language::Typescript, 1),
        ];
        let mut references = Vec::new();
        for line in 3..size + 3 {
            for (name, column) in [("helper", 0), ("missing", 10)] {
                references.push(UnresolvedReference {
                    from_node_id: caller.clone(), reference_name: name.into(), reference_kind: EdgeKind::Calls.into(),
                    line, column, file_path: Some(path.into()), language: Some(Language::Typescript),
                    candidates: None, row_id: None,
                });
            }
        }
        let file = FileRecord {
            path: path.into(), content_hash: "h".into(), language: Language::Typescript, size: text.len() as u64,
            modified_at: 0, indexed_at: 0, node_count: 2, errors: None, generated: None,
        };
        write(&t.store, &StoreBatch {
            nodes: &nodes, references: &references, files: &[file], ..StoreBatch::default()
        }).expect("seed call project");
    }
    t
}
