// codechi:test rit
//! Suspect calls through a real overlay and its base.

use serde_json::json;
use shared::test_support::TempDir;
use shared::{Edge, EdgeKind, FileRecord, Language, Node};
use store::location::database_path;
use store::{FileWrites, LayeredStore, Store, StoreBatch};
use tool_support::project::IndexedProject;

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
        test_level: None,
        generated: Some(false),
        reads_env: None,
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
    let dir = TempDir::new("suspects-overlay");
    let base = dir.path.join("base");
    let overlay = dir.path.join("overlay");
    let writer = Store::open_writer(&database_path(&base)).unwrap();
    let nodes = [
        node("target", "Target", "target.ts"),
        node("base-caller", "BaseCaller", "base.ts"),
        node("deleted-caller", "DeletedCaller", "deleted.ts"),
    ];
    let edges = [suspect("base-caller"), suspect("deleted-caller")];
    let files = [file("target.ts"), file("base.ts"), file("deleted.ts")];
    writer
        .write_batch(&StoreBatch {
            nodes: &nodes,
            edges: &edges,
            files: &files,
            references: &[],
        })
        .unwrap();
    writer.close().unwrap();
    let layer = LayeredStore::create(
        &database_path(&overlay),
        Box::new(Store::open_reader(&database_path(&base)).unwrap()),
    )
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
    drop(layer);

    let project = IndexedProject::open_overlay(&overlay, &[base.clone()]).unwrap();
    let result = tool_suspects::handlers::suspects::handle_suspects(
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
