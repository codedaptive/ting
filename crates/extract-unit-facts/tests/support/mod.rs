use shared_model::facts::{FileFacts, FunctionFacts};
use serde_json::json;
use shared_model::ExtractionResult;

pub fn facts(source: &str, python: bool, names: &[(usize, &str)]) -> (FileFacts, Vec<FunctionFacts>) {
    let mut parser = tree_sitter::Parser::new();
    let grammar = if python {
        tree_sitter_python::LANGUAGE
    } else {
        tree_sitter_rust::LANGUAGE
    };
    parser.set_language(&grammar.into()).unwrap();
    let tree = parser.parse(source, None).unwrap();
    let mut result = ExtractionResult::default();
    for (line, name) in std::iter::once(&(0, "file:p/main.py")).chain(names) {
        let kind = if *line == 0 { "file" } else { "function" };
        let language = if python { "python" } else { "rust" };
        result.nodes.push(
            serde_json::from_value(json!({
                "id":name,"name":name,"kind":kind,"filePath":"p/main.py","language":language,
                "qualifiedName":name,"startLine":line,"endLine":line,"startColumn":0,"endColumn":0,"updatedAt":0
            }))
            .unwrap(),
        );
    }
    for id in std::iter::once("module").chain(names.iter().map(|v| v.1)) {
        result.edges.push(
            serde_json::from_value(json!({"source":"file:p/main.py","target":id,
            "kind":"contains","metadata":{"kept":1}}))
            .unwrap(),
        );
    }
    extract_unit_facts::record(&mut result, tree.root_node(), |n| &source[n.byte_range()]);
    let mut metadata = result.edges.into_iter().map(|e| e.metadata.unwrap());
    let file = metadata.next().unwrap();
    assert_eq!(file["kept"], 1);
    (
        serde_json::from_value(file["fileFacts"].clone()).unwrap(),
        metadata
            .map(|m| serde_json::from_value(m["functionFacts"].clone()).unwrap())
            .collect(),
    )
}
