use graph_api::FileWrites;
use graph_data::StoreBatch;
use graph_memory::MemoryGraph;
use resolve_context_memory::MemoryContext;
use serde_json::json;

#[test]
fn library_and_fixtures() {
    let graph = MemoryGraph::default();
    let mut ctx = MemoryContext::default();
    for path in ["p/lib.py", "p/conftest.py", "tests/helpers.py", "p/test_setup.py"] {
        let text = "def fixture(): return 1";
        ctx.add_file(path, text);
        let file = serde_json::from_value(json!({"path":path,"language":"python",
            "contentHash":source_hash::hash_content(text),"size":23,"modifiedAt":0,"indexedAt":1,"nodeCount":1}))
        .unwrap();
        let node = serde_json::from_value(json!({"id":path,"name":"fixture","qualifiedName":"fixture",
            "filePath":path,"kind":"function","language":"python","startLine":1,"endLine":1,
            "startColumn":0,"endColumn":23,"updatedAt":0}))
        .unwrap();
        let edge = serde_json::from_value(json!({"source":format!("file:{path}"),"target":path,
            "kind":"contains","metadata":{"functionFacts":{"version":shared_model::facts::FUNCTION_FACTS_VERSION,"public":true,"test":false,
            "body":["abc",2],"identifiers":[]}}}))
        .unwrap();
        graph
            .write_batch(&StoreBatch {
                files: &[file],
                nodes: &[node],
                edges: &[edge],
                ..Default::default()
            })
            .unwrap();
    }
    let view = resolve_paths::units(&graph, &ctx).unwrap();
    assert_eq!(view.public, ["p/lib.py".into()].into());
    assert_eq!(view.bodies.len(), 4);
    let index = resolve_paths::read(&graph, view, |_, _, _, _| false).unwrap();
    assert_eq!(index.nodes.len(), 4);
    assert!(index.edges.is_empty());
}

#[test]
fn methods_require_a_visible_owner() {
    let graph = MemoryGraph::default();
    let mut ctx = MemoryContext::default();
    let text = "class Api:\n def run(self): pass\nclass _Private:\n def run(self): pass";
    ctx.add_file("src/a.py", text);
    let file = serde_json::from_value(json!({"path":"src/a.py","language":"python",
        "contentHash":source_hash::hash_content(text),"size":text.len(),"modifiedAt":0,"indexedAt":1,"nodeCount":2}))
    .unwrap();
    let mut nodes = vec![];
    let mut edges = vec![];
    for (id, line) in [("Api", 2), ("_Private", 4)] {
        nodes.push(
            serde_json::from_value(json!({"id":id,"name":"run","qualifiedName":format!("{id}::run"),
            "filePath":"src/a.py","kind":"method","language":"python","startLine":line,"endLine":line,
            "startColumn":1,"endColumn":19,"updatedAt":0}))
            .unwrap(),
        );
        edges.push(
            serde_json::from_value(json!({"source":"file:src/a.py","target":id,
            "kind":"contains","metadata":{"functionFacts":{"version":shared_model::facts::FUNCTION_FACTS_VERSION,"public":false,"test":false,"identifiers":[]}}}))
            .unwrap(),
        );
    }
    graph
        .write_batch(&StoreBatch {
            files: &[file],
            nodes: &nodes,
            edges: &edges,
            ..Default::default()
        })
        .unwrap();
    let view = resolve_paths::units(&graph, &ctx).unwrap();
    assert_eq!(view.public, ["Api".into()].into());
}

#[test]
fn old_facts_need_a_rebuild() {
    let graph = MemoryGraph::default();
    let mut ctx = MemoryContext::default();
    for (i, version) in [None, Some(1)].into_iter().enumerate() {
        let path = format!("p/{i}.py");
        let src = "def f(): return run()";
        ctx.add_file(&path, src);
        let file = serde_json::from_value(json!({"path":path,"language":"python",
            "contentHash":source_hash::hash_content(src),"size":src.len(),"modifiedAt":0,"indexedAt":1,"nodeCount":1}))
        .unwrap();
        let node = serde_json::from_value(json!({"id":path,"name":"f","qualifiedName":"f",
            "filePath":path,"kind":"function","language":"python","startLine":1,"endLine":1,
            "startColumn":0,"endColumn":21,"updatedAt":0})).unwrap();
        let mut facts = json!({"body":["old",25],"public":true,"test":false,"identifiers":[]});
        if let Some(v) = version { facts["version"] = json!(v); }
        let edge = serde_json::from_value(json!({"source":format!("file:{path}"),"target":path,
            "kind":"contains","metadata":{"functionFacts":facts}})).unwrap();
        graph.write_batch(&StoreBatch { files:&[file], nodes:&[node], edges:&[edge], ..Default::default() }).unwrap();
    }
    let view = resolve_paths::units(&graph, &ctx).unwrap();
    assert!(view.bodies.is_empty() && view.public.is_empty() && view.forwards.is_empty());
    assert!(view.reasons.iter().any(|(k, s)| k == "not-indexed" && s.contains("rebuild the index")));
}

#[test]
fn python_imports_and_folders() {
    let graph = MemoryGraph::default();
    let mut ctx = MemoryContext::default();
    for path in ["worker.py", "pkg/helper.py", "pkg/sub/mod.py"] {
        let imports = if path == "worker.py" {
            vec!["import signal", "from dataclasses import dataclass", "import ctypes.util",
                "from pkg import helper", "import signal_lost"]
        } else {
            vec![]
        };
        let text = imports.join("\n");
        ctx.add_file(path, &text);
        let file = serde_json::from_value(json!({"path":path,"language":"python",
            "contentHash":source_hash::hash_content(&text),"size":text.len(),"modifiedAt":0,"indexedAt":1,"nodeCount":0}))
        .unwrap();
        let mut facts = shared_model::facts::FileFacts::default();
        facts.imports = imports.iter().enumerate().map(|(i,s)| (i as u32+1,s.to_string(),true)).collect();
        let edge = serde_json::from_value(json!({"source":format!("file:{path}"),"target":path,
            "kind":"contains","metadata":{"fileFacts":facts}})).unwrap();
        graph.write_batch(&StoreBatch { files:&[file], edges:&[edge], ..Default::default() }).unwrap();
    }
    let view = resolve_paths::units(&graph, &ctx).unwrap();
    assert_eq!(view.folders["worker.py"], ".");
    assert_eq!(view.folders["pkg/sub/mod.py"], "pkg/sub");
    assert_eq!(view.imports.first().unwrap().target, "pkg/helper.py");
    assert_eq!(view.reasons.len(), 1);
    assert!(view.reasons[0].1.starts_with("1 unresolved import sites"));
    assert!(view.reasons[0].1.contains("signal_lost"));
}
