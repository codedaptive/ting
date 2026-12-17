//! The handler sees the merged rows, including deletions made in the overlay.

use serde_json::json;
use shared_model::{Edge, EdgeKind, FileRecord, Language, Node};
use graph_api::{FileWrites, NodeReads, EdgeReads, FileReads};
use graph_data::StoreBatch;
use graph_memory::MemoryGraph;
use project_fake::FakeProject;

fn node(id: &str, name: &str, path: &str) -> Node {
    serde_json::from_value(json!({
        "id": id, "kind": "function", "name": name, "qualifiedName": name,
        "filePath": path, "language": "typescript", "startLine": 1, "endLine": 1,
        "startColumn": 0, "endColumn": 0, "updatedAt": 0
    }))
    .unwrap()
}

fn file(path: &str) -> FileRecord {
    FileRecord {
        path: path.into(),
        content_hash: path.into(),
        language: Language::Typescript,
        size: 1,
        modified_at: 1,
        indexed_at: 1,
        node_count: 1,
        errors: None,
        generated: Some(false),
    }
}

fn suspect(source: &str) -> Edge {
    Edge {
        source: source.into(),
        target: "target".into(),
        kind: EdgeKind::Calls,
        metadata: json!({"resolvedBy":"fuzzy", "confidence":0.5, "refName":"Target"})
            .as_object()
            .cloned(),
        line: Some(1),
        column: None,
        provenance: None,
    }
}

#[test]
fn zit_suspects_merge_base_and_overlay_and_hide_deleted_calls() {
    let layer = MemoryGraph::default();
    let nodes = [
        node("target", "Target", "target.ts"),
        node("base-caller", "BaseCaller", "base.ts"),
        node("deleted-caller", "DeletedCaller", "deleted.ts"),
    ];
    let edges = [suspect("base-caller"), suspect("deleted-caller")];
    let files = [file("target.ts"), file("base.ts"), file("deleted.ts")];
    layer
        .write_batch(&StoreBatch {
            nodes: &nodes,
            edges: &edges,
            files: &files,
            references: &[],
        })
        .unwrap();
    layer.delete_file_rows("deleted.ts").unwrap();
    let nodes = [node("overlay-caller", "OverlayCaller", "new.ts")];
    let edges = [suspect("overlay-caller")];
    let files = [file("new.ts")];
    layer
        .write_batch(&StoreBatch {
            nodes: &nodes,
            edges: &edges,
            files: &files,
            references: &[],
        })
        .unwrap();
    let files = layer.all_files().unwrap();
    let nodes = layer.nodes_by_ids(&["target", "base-caller", "deleted-caller", "overlay-caller"]).unwrap();
    let edges = layer.edges_of_kind(&[]).unwrap();
    let project = FakeProject::with_rows("/overlay", &StoreBatch {
        files: &files, nodes: &nodes, edges: &edges, ..Default::default()
    }).unwrap().over_base(Default::default(), vec!["overlay-caller".into()]);
    let result = tool_suspects_handler::handlers::suspects::handle_suspects(
        &project,
        json!({"limit":"all"}).as_object().unwrap(),
        None,
    );
    let answer = &result.content[0].text;
    assert!(!result.is_error, "{answer}");
    for token in ["Target", "BaseCaller", "base.ts", "OverlayCaller", "new.ts"] {
        assert!(answer.contains(token), "missing {token}: {answer}");
    }
    for token in ["DeletedCaller", "deleted.ts"] {
        assert!(!answer.contains(token), "unexpected {token}: {answer}");
    }
}
