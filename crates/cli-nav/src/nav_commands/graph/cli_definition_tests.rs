// codechi:test rit
use super::cli_definition;
use ::shared::Node;
use serde_json::{json, Value};

fn node(id: &str, line: u32) -> Node {
    serde_json::from_value(json!({
        "id": id, "kind": "method", "name": "convert", "qualifiedName": "Overloads::convert",
        "filePath": "Overloads.java", "language": "java", "startLine": line, "endLine": line,
        "startColumn": 0, "endColumn": 0, "updatedAt": 0,
    }))
    .unwrap()
}

#[test]
fn the_head_is_the_definition_and_every_member_a_root() {
    let shape = Value::Object(cli_definition(&[node("first", 4), node("second", 5)]));
    assert_eq!(
        serde_json::to_string(&shape).unwrap(),
        concat!(
            r#"{"definition":{"name":"convert","kind":"method","filePath":"Overloads.java","startLine":4,"#,
            r#""id":"first","qualifiedName":"Overloads::convert","language":"java"},"roots":["first","second"]}"#
        )
    );
}
